//! XP, levels and recording streaks.
//!
//! Every award is a row in `xp_events`; `(user_id, kind, ref)` makes awards
//! idempotent. Rows with kind `day` (0 points) mark the local days on which the
//! user recorded something, and the streak is computed from them. A streak
//! survives one missed day per ISO week (an automatic "day off").

use std::collections::{BTreeSet, HashSet};

use chrono::{DateTime, Datelike, Duration, NaiveDate, Utc};
use serde::Serialize;
use sqlx::PgPool;

use super::{
    budgets, groups,
    period::{self, Period},
    users::User,
};
use crate::error::AppResult;

/// XP per recorded transaction; only the first [`RECORDS_PER_DAY`] of a day count.
pub const XP_RECORD: i32 = 10;
pub const RECORDS_PER_DAY: i64 = 5;
/// Daily streak bonus: 2 XP per streak day, at most 20.
pub const XP_STREAK_PER_DAY: i32 = 2;
pub const XP_STREAK_MAX: i32 = 20;
/// A savings deposit (once per goal per day).
pub const XP_SAVING: i32 = 15;
/// A bill recorded on or before its due date.
pub const XP_BILL_ON_TIME: i32 = 10;
/// A finished monthly period in which no budget of the group was exceeded.
pub const XP_BUDGET_KEPT: i32 = 50;
/// Streak lengths worth a celebration.
pub const MILESTONES: [i32; 5] = [7, 30, 100, 200, 365];
/// How far back the streak is computed.
const STREAK_LOOKBACK_DAYS: i64 = 400;

/// What the user just did.
#[derive(Debug, Clone)]
pub enum Action {
    /// Recorded something (transaction, transfer, split, import). `key` is unique
    /// per record, e.g. `tx:12`, `transfer:3`.
    Record { key: String },
    /// Added money to a savings goal.
    Saving { goal_id: i64 },
    /// Recorded a bill whose due date is `due`.
    Bill { recurring_id: i64, due: NaiveDate },
}

impl Reward {
    /// Several rewards from one message, as one.
    pub fn merge(rewards: Vec<Reward>) -> Option<Reward> {
        let mut it = rewards.into_iter();
        let mut acc = it.next()?;
        for r in it {
            acc.gained += r.gained;
            acc.xp = r.xp;
            acc.level = r.level;
            acc.level_up |= r.level_up;
            acc.streak = r.streak;
            acc.milestone = acc.milestone.or(r.milestone);
        }
        Some(acc)
    }
}

impl Action {
    pub fn tx(id: i64) -> Self {
        Self::Record {
            key: format!("tx:{id}"),
        }
    }
}

/// What an action earned, for the bot reply and the web toast.
#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct Reward {
    pub gained: i32,
    pub xp: i64,
    pub level: i32,
    /// `true` when this action crossed into a new level.
    pub level_up: bool,
    pub streak: i32,
    /// A streak milestone reached today (7, 30, 100…), only on the day's first record.
    pub milestone: Option<i32>,
}

#[derive(Debug, Clone, Copy, Serialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum DayState {
    Done,
    /// Missed, but forgiven as the week's day off.
    Off,
    Missed,
    /// Today, nothing recorded yet.
    Pending,
    /// Later this week.
    Upcoming,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct DayMark {
    pub day: NaiveDate,
    pub state: DayState,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct Progress {
    pub xp: i64,
    pub level: i32,
    /// XP at which the current level started and the next one starts.
    pub level_xp: i64,
    pub next_level_xp: i64,
    pub streak: i32,
    pub best_streak: i32,
    pub today_done: bool,
    /// The week's day off has been used.
    pub day_off_used: bool,
    /// The last 7 days, oldest first.
    pub week: Vec<DayMark>,
}

#[derive(Debug, Clone, Serialize)]
pub struct MemberProgress {
    pub user_id: i64,
    pub display_name: String,
    pub level: i32,
    pub streak: i32,
    pub today_done: bool,
}

/// Total XP needed to reach `level` (level 1 starts at 0): 100, 300, 600, 1000…
pub fn level_floor(level: i32) -> i64 {
    let n = i64::from(level.max(1));
    50 * n * (n - 1)
}

pub fn level_for(xp: i64) -> i32 {
    let mut level = 1;
    while level_floor(level + 1) <= xp {
        level += 1;
    }
    level
}

fn iso_week(d: NaiveDate) -> (i32, u32) {
    let w = d.iso_week();
    (w.year(), w.week())
}

/// Current streak at `today` and the forgiven days it used. Today not being
/// recorded yet does not break it.
pub fn streak_at(days: &BTreeSet<NaiveDate>, today: NaiveDate) -> (i32, HashSet<NaiveDate>) {
    let mut streak = 0;
    let mut used_weeks = HashSet::new();
    let mut off = HashSet::new();
    let mut d = if days.contains(&today) {
        today
    } else {
        today - Duration::days(1)
    };
    loop {
        if days.contains(&d) {
            streak += 1;
        } else if streak > 0 || d == today - Duration::days(1) {
            // A gap is forgiven once per ISO week, only between two recorded days.
            let before = d - Duration::days(1);
            if days.contains(&before) && used_weeks.insert(iso_week(d)) {
                off.insert(d);
            } else {
                break;
            }
        } else {
            break;
        }
        d -= Duration::days(1);
    }
    (streak, off)
}

/// Longest streak ever, with the same day-off rule.
pub fn best_streak(days: &BTreeSet<NaiveDate>) -> i32 {
    let mut best = 0;
    let mut run = 0;
    let mut used_weeks = HashSet::new();
    let mut prev: Option<NaiveDate> = None;
    for &d in days {
        match prev {
            Some(p) if (d - p).num_days() == 1 => run += 1,
            Some(p)
                if (d - p).num_days() == 2
                    && used_weeks.insert(iso_week(p + Duration::days(1))) =>
            {
                run += 1
            }
            _ => {
                run = 1;
                used_weeks.clear();
            }
        }
        best = best.max(run);
        prev = Some(d);
    }
    best
}

/// Seven dots for the streak, like a habit app: they start on the day the current streak began
/// (today, with no streak yet) and fill to the right; later days show as upcoming. Once the
/// streak is a week or longer, the last seven days end with today.
pub fn week_marks(days: &BTreeSet<NaiveDate>, today: NaiveDate) -> Vec<DayMark> {
    let (_, off) = streak_at(days, today);
    let in_run = |d: NaiveDate| days.contains(&d) || off.contains(&d);
    let mut start = today;
    while start > today - Duration::days(6) && in_run(start - Duration::days(1)) {
        start -= Duration::days(1);
    }
    (0..7)
        .map(|i| {
            let day = start + Duration::days(i);
            let state = if day > today {
                DayState::Upcoming
            } else if days.contains(&day) {
                DayState::Done
            } else if off.contains(&day) {
                DayState::Off
            } else if day == today {
                DayState::Pending
            } else {
                DayState::Missed
            };
            DayMark { day, state }
        })
        .collect()
}

async fn active_days(
    pool: &PgPool,
    user_id: i64,
    today: NaiveDate,
) -> AppResult<BTreeSet<NaiveDate>> {
    let rows: Vec<NaiveDate> = sqlx::query_scalar(
        "SELECT day FROM xp_events WHERE user_id = $1 AND kind = 'day' AND day >= $2",
    )
    .bind(user_id)
    .bind(today - Duration::days(STREAK_LOOKBACK_DAYS))
    .fetch_all(pool)
    .await?;
    Ok(rows.into_iter().collect())
}

async fn all_days(pool: &PgPool, user_id: i64) -> AppResult<BTreeSet<NaiveDate>> {
    let rows: Vec<NaiveDate> =
        sqlx::query_scalar("SELECT day FROM xp_events WHERE user_id = $1 AND kind = 'day'")
            .bind(user_id)
            .fetch_all(pool)
            .await?;
    Ok(rows.into_iter().collect())
}

async fn total_xp(pool: &PgPool, user_id: i64) -> AppResult<i64> {
    Ok(sqlx::query_scalar(
        "SELECT COALESCE(SUM(points), 0)::BIGINT FROM xp_events WHERE user_id = $1",
    )
    .bind(user_id)
    .fetch_one(pool)
    .await?)
}

/// Inserts an award; returns the points actually added (0 if it already existed).
async fn award(
    pool: &PgPool,
    user_id: i64,
    kind: &str,
    reference: &str,
    day: NaiveDate,
    points: i32,
) -> AppResult<Option<i32>> {
    Ok(sqlx::query_scalar(
        "INSERT INTO xp_events (user_id, kind, ref, day, points) VALUES ($1, $2, $3, $4, $5) \
         ON CONFLICT (user_id, kind, ref) DO NOTHING RETURNING points",
    )
    .bind(user_id)
    .bind(kind)
    .bind(reference)
    .bind(day)
    .bind(points)
    .fetch_optional(pool)
    .await?)
}

fn today_of(user: &User, now: DateTime<Utc>) -> NaiveDate {
    period::today_in(&user.timezone, now)
}

/// Awards "budget kept" for the last finished monthly period, per group the
/// user was already in, when no budget of that group was exceeded.
async fn award_budgets(pool: &PgPool, user: &User, today: NaiveDate) -> AppResult<i32> {
    let start_day = u32::try_from(user.period_start_day).unwrap_or(1);
    let (current_start, _) = period::range(Period::Month, today, start_day);
    let (from, to) = period::range(Period::Month, current_start - Duration::days(1), start_day);
    let joined: Vec<(i64, DateTime<Utc>)> =
        sqlx::query_as("SELECT group_id, joined_at FROM group_members WHERE user_id = $1")
            .bind(user.id)
            .fetch_all(pool)
            .await?;
    let mut gained = 0;
    for (gid, joined_at) in joined {
        if joined_at.date_naive() > from {
            continue;
        }
        let status = budgets::status(pool, gid, from, to).await?;
        if status.is_empty() || status.iter().any(|b| b.spent > b.budget) {
            continue;
        }
        let reference = format!("{gid}:{from}");
        if let Some(p) = award(pool, user.id, "budget", &reference, today, XP_BUDGET_KEPT).await? {
            gained += p;
        }
    }
    Ok(gained)
}

/// XP for a won weekly challenge (once per challenge).
pub async fn award_challenge(
    pool: &PgPool,
    user_id: i64,
    challenge_id: i64,
    day: NaiveDate,
    points: i32,
) -> AppResult<()> {
    award(
        pool,
        user_id,
        "challenge",
        &challenge_id.to_string(),
        day,
        points,
    )
    .await?;
    Ok(())
}

/// Records an action: marks today as active, awards its XP and the daily
/// streak bonus. Never fails the caller's action: errors are logged by callers.
pub async fn reward(
    pool: &PgPool,
    user: &User,
    action: Action,
    now: DateTime<Utc>,
) -> AppResult<Reward> {
    let today = today_of(user, now);
    let xp_before = total_xp(pool, user.id).await?;
    let mut gained = 0;

    let first_today = award(pool, user.id, "day", &today.to_string(), today, 0)
        .await?
        .is_some();

    let records_today: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM xp_events WHERE user_id = $1 AND kind = 'record' AND day = $2",
    )
    .bind(user.id)
    .bind(today)
    .fetch_one(pool)
    .await?;
    let record_points = if records_today < RECORDS_PER_DAY {
        XP_RECORD
    } else {
        0
    };

    match action {
        Action::Record { key } => {
            gained += award(pool, user.id, "record", &key, today, record_points)
                .await?
                .unwrap_or(0);
        }
        Action::Saving { goal_id } => {
            let reference = format!("{goal_id}:{today}");
            gained += award(pool, user.id, "saving", &reference, today, XP_SAVING)
                .await?
                .unwrap_or(0);
        }
        Action::Bill { recurring_id, due } => {
            let reference = format!("{recurring_id}:{due}");
            let points = if today <= due { XP_BILL_ON_TIME } else { 0 };
            gained += award(pool, user.id, "bill", &reference, today, points)
                .await?
                .unwrap_or(0);
        }
    }

    let days = active_days(pool, user.id, today).await?;
    let (streak, _) = streak_at(&days, today);
    let mut milestone = None;
    if first_today {
        let bonus = (streak * XP_STREAK_PER_DAY).min(XP_STREAK_MAX);
        gained += award(pool, user.id, "streak", &today.to_string(), today, bonus)
            .await?
            .unwrap_or(0);
        milestone = MILESTONES.contains(&streak).then_some(streak);
    }
    gained += award_budgets(pool, user, today).await?;

    let xp = xp_before + i64::from(gained);
    let level = level_for(xp);
    Ok(Reward {
        gained,
        xp,
        level,
        level_up: level > level_for(xp_before),
        streak,
        milestone,
    })
}

/// [`reward`] that logs instead of failing: XP must never break recording.
pub async fn reward_logged(
    pool: &PgPool,
    user: &User,
    action: Action,
    now: DateTime<Utc>,
) -> Option<Reward> {
    match reward(pool, user, action, now).await {
        Ok(r) => Some(r),
        Err(e) => {
            tracing::warn!(user_id = user.id, error = ?e, "progress: reward failed");
            None
        }
    }
}

pub async fn get(pool: &PgPool, user: &User, now: DateTime<Utc>) -> AppResult<Progress> {
    let today = today_of(user, now);
    award_budgets(pool, user, today).await?;
    let xp = total_xp(pool, user.id).await?;
    let level = level_for(xp);
    let days = all_days(pool, user.id).await?;
    let (streak, off) = streak_at(&days, today);
    let week = iso_week(today);
    Ok(Progress {
        xp,
        level,
        level_xp: level_floor(level),
        next_level_xp: level_floor(level + 1),
        streak,
        best_streak: best_streak(&days).max(streak),
        today_done: days.contains(&today),
        day_off_used: off.iter().any(|d| iso_week(*d) == week),
        week: week_marks(&days, today),
    })
}

/// Level and streak of every member of a group (no amounts).
pub async fn for_group(
    pool: &PgPool,
    crypto: &crate::crypto::Crypto,
    gid: i64,
    now: DateTime<Utc>,
) -> AppResult<Vec<MemberProgress>> {
    let members = groups::list_members(pool, crypto, gid).await?;
    let mut out = Vec::with_capacity(members.len());
    for m in members {
        let tz: Option<String> = sqlx::query_scalar("SELECT timezone FROM users WHERE id = $1")
            .bind(m.user_id)
            .fetch_optional(pool)
            .await?;
        let today = period::today_in(tz.as_deref().unwrap_or("Asia/Jakarta"), now);
        let days = active_days(pool, m.user_id, today).await?;
        let xp = total_xp(pool, m.user_id).await?;
        out.push(MemberProgress {
            user_id: m.user_id,
            display_name: m.display_name,
            level: level_for(xp),
            streak: streak_at(&days, today).0,
            today_done: days.contains(&today),
        });
    }
    out.sort_by(|a, b| b.streak.cmp(&a.streak).then(b.level.cmp(&a.level)));
    Ok(out)
}

/// Current streak only, for the evening reminder.
pub async fn streak(pool: &PgPool, user: &User, now: DateTime<Utc>) -> AppResult<i32> {
    let today = today_of(user, now);
    let days = active_days(pool, user.id, today).await?;
    Ok(streak_at(&days, today).0)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn d(s: &str) -> NaiveDate {
        s.parse().unwrap()
    }

    fn set(days: &[&str]) -> BTreeSet<NaiveDate> {
        days.iter().map(|s| d(s)).collect()
    }

    #[test]
    fn levels() {
        assert_eq!(level_for(0), 1);
        assert_eq!(level_for(99), 1);
        assert_eq!(level_for(100), 2);
        assert_eq!(level_for(299), 2);
        assert_eq!(level_for(300), 3);
        assert_eq!(level_floor(4), 600);
    }

    #[test]
    fn streak_counts_back_and_today_is_optional() {
        // 2026-12-21 is a Monday.
        let days = set(&["2026-12-21", "2026-12-22", "2026-12-23"]);
        assert_eq!(streak_at(&days, d("2026-12-23")).0, 3);
        // Today (24th) not recorded yet: still 3.
        assert_eq!(streak_at(&days, d("2026-12-24")).0, 3);
        assert_eq!(streak_at(&set(&[]), d("2026-12-24")).0, 0);
    }

    #[test]
    fn one_day_off_per_week() {
        // Missed Wed 23rd, forgiven.
        let days = set(&["2026-12-21", "2026-12-22", "2026-12-24", "2026-12-25"]);
        let (s, off) = streak_at(&days, d("2026-12-25"));
        assert_eq!(s, 4);
        assert!(off.contains(&d("2026-12-23")));
        // A second miss in the same week breaks it.
        let days = set(&["2026-12-21", "2026-12-23", "2026-12-25"]);
        assert_eq!(streak_at(&days, d("2026-12-25")).0, 2);
        // Two days in a row break it.
        let days = set(&["2026-12-21", "2026-12-22", "2026-12-25"]);
        assert_eq!(streak_at(&days, d("2026-12-25")).0, 1);
        // Misses in different weeks are both forgiven.
        let days = set(&["2026-12-18", "2026-12-20", "2026-12-21", "2026-12-23"]);
        assert_eq!(streak_at(&days, d("2026-12-23")).0, 4);
    }

    #[test]
    fn yesterday_missed_today_pending_still_alive_with_day_off() {
        let days = set(&["2026-12-21", "2026-12-22"]);
        // Today 24th, nothing yet, yesterday missed: forgiven, streak stays 2.
        assert_eq!(streak_at(&days, d("2026-12-24")).0, 2);
        // Today 25th: two days missed, gone.
        assert_eq!(streak_at(&days, d("2026-12-25")).0, 0);
    }

    #[test]
    fn best_and_week() {
        let days = set(&[
            "2026-12-01",
            "2026-12-02",
            "2026-12-03",
            "2026-12-10",
            "2026-12-12",
        ]);
        assert_eq!(best_streak(&days), 3);
        let days = set(&["2026-12-21", "2026-12-23"]);
        // Thursday 24 Dec, streak since Monday (Tuesday forgiven): starts on Monday.
        let week = week_marks(&days, d("2026-12-24"));
        assert_eq!(week.len(), 7);
        assert_eq!(week[0].day, d("2026-12-21"));
        assert_eq!(week[0].state, DayState::Done);
        assert_eq!(week[1].state, DayState::Off);
        assert_eq!(week[2].state, DayState::Done);
        assert_eq!(week[3].state, DayState::Pending);
        assert_eq!(week[4].state, DayState::Upcoming);
        assert_eq!(week[6].day, d("2026-12-27"));
        // A new streak starts at the left.
        let week = week_marks(&set(&["2026-12-26"]), d("2026-12-27"));
        assert_eq!(week[0].day, d("2026-12-26"));
        assert_eq!(week[0].state, DayState::Done);
        assert_eq!(week[1].state, DayState::Pending);
        assert_eq!(week[2].state, DayState::Upcoming);
        // No streak: today is first.
        let week = week_marks(&set(&["2026-12-20"]), d("2026-12-27"));
        assert_eq!(week[0].day, d("2026-12-27"));
        assert_eq!(week[0].state, DayState::Pending);
        // A long streak: the last seven days, ending today.
        let long = set(&[
            "2026-12-18",
            "2026-12-19",
            "2026-12-20",
            "2026-12-21",
            "2026-12-22",
            "2026-12-23",
            "2026-12-24",
            "2026-12-25",
            "2026-12-26",
            "2026-12-27",
        ]);
        let week = week_marks(&long, d("2026-12-27"));
        assert_eq!(week[0].day, d("2026-12-21"));
        assert_eq!(week[6].day, d("2026-12-27"));
        assert!(week.iter().all(|m| m.state == DayState::Done));
    }
}

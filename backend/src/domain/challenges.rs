//! Weekly savings challenges.
//!
//! Every week (Monday to Sunday in the user's timezone) the user is offered
//! three challenges built from the four weeks before in their active group,
//! and picks one. It is settled (XP awarded when won) as soon as it is won, or
//! once the week is over.

use chrono::{DateTime, Datelike, Duration, NaiveDate, Utc};
use serde::{Deserialize, Serialize};
use sqlx::{FromRow, PgPool};

use super::{period, progress, users::User};
use crate::{
    error::{AppError, AppResult},
    i18n::Msg,
};

/// Weeks of history the offers are based on.
const HISTORY_WEEKS: i64 = 4;
/// Smallest weekly spending worth a category challenge.
const MIN_CATEGORY_WEEKLY: i64 = 50_000;
const MIN_TOTAL_WEEKLY: i64 = 100_000;
/// Days (of 7) to record on for `record_days`.
const RECORD_DAYS_TARGET: i64 = 6;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Kind {
    /// Spend at most `target` in one category.
    CategoryCap,
    /// Spend at most `target` in total.
    TotalCap,
    /// `target` days without any expense.
    NoSpend,
    /// Put at least `target` into savings goals.
    SaveGoal,
    /// Record something on `target` days.
    RecordDays,
}

impl Kind {
    fn as_str(self) -> &'static str {
        match self {
            Kind::CategoryCap => "category_cap",
            Kind::TotalCap => "total_cap",
            Kind::NoSpend => "no_spend",
            Kind::SaveGoal => "save_goal",
            Kind::RecordDays => "record_days",
        }
    }

    fn parse(s: &str) -> Kind {
        match s {
            "category_cap" => Kind::CategoryCap,
            "total_cap" => Kind::TotalCap,
            "no_spend" => Kind::NoSpend,
            "save_goal" => Kind::SaveGoal,
            _ => Kind::RecordDays,
        }
    }

    /// Caps are won by staying under the target until the week ends; the
    /// others as soon as the target is reached.
    pub fn is_cap(self) -> bool {
        matches!(self, Kind::CategoryCap | Kind::TotalCap)
    }
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq, FromRow)]
pub struct CategoryRef {
    pub id: i64,
    pub name: String,
    pub icon: String,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct Offer {
    pub kind: Kind,
    pub category: Option<CategoryRef>,
    pub target: i64,
    pub baseline: i64,
    pub xp: i32,
}

#[derive(Debug, Clone, Copy, Serialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum Status {
    Active,
    Won,
    Lost,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct Challenge {
    pub id: i64,
    pub group_id: i64,
    pub week_start: NaiveDate,
    pub week_end: NaiveDate,
    pub kind: Kind,
    pub category: Option<CategoryRef>,
    pub target: i64,
    pub baseline: i64,
    /// Spent so far (caps), days so far (no_spend, record_days) or saved so far.
    pub current: i64,
    pub xp: i32,
    pub status: Status,
    /// A cap already went over: it will be lost when the week ends.
    pub over: bool,
}

#[derive(Debug, Clone, Serialize)]
pub struct WeekState {
    pub week_start: NaiveDate,
    pub week_end: NaiveDate,
    pub current: Option<Challenge>,
    /// The three choices, only while nothing was picked this week.
    pub offers: Vec<Offer>,
    /// Last week's challenge, if any.
    pub last: Option<Challenge>,
}

#[derive(FromRow)]
struct Row {
    id: i64,
    group_id: i64,
    week_start: NaiveDate,
    kind: String,
    category_id: Option<i64>,
    cat_name: Option<String>,
    cat_icon: Option<String>,
    target: i64,
    baseline: i64,
    xp: i32,
    status: String,
}

const SELECT: &str = "SELECT ch.id, ch.group_id, ch.week_start, ch.kind, ch.category_id, \
     c.name AS cat_name, c.icon AS cat_icon, ch.target, ch.baseline, ch.xp, ch.status \
     FROM challenges ch LEFT JOIN categories c ON c.id = ch.category_id";

pub fn week_of(day: NaiveDate) -> (NaiveDate, NaiveDate) {
    let start = day - Duration::days(i64::from(day.weekday().num_days_from_monday()));
    (start, start + Duration::days(6))
}

/// Rounds down to a "nice" amount: 10rb steps, at least 10rb.
fn nice_cap(v: i64) -> i64 {
    ((v / 10_000) * 10_000).max(10_000)
}

/// Rounds up to 50rb steps, at least 50rb.
fn nice_saving(v: i64) -> i64 {
    (((v + 49_999) / 50_000) * 50_000).max(50_000)
}

async fn expense_sum(
    pool: &PgPool,
    (gid, uid): (i64, i64),
    category: Option<i64>,
    from: NaiveDate,
    to: NaiveDate,
) -> AppResult<i64> {
    Ok(sqlx::query_scalar(
        "SELECT COALESCE(SUM(amount), 0)::BIGINT FROM transactions \
         WHERE group_id = $1 AND kind = 'expense' AND occurred_on BETWEEN $2 AND $3 \
         AND ($4::BIGINT IS NULL OR category_id = $4) AND created_by = $5",
    )
    .bind(gid)
    .bind(from)
    .bind(to)
    .bind(category)
    .bind(uid)
    .fetch_one(pool)
    .await?)
}

async fn spend_days(
    pool: &PgPool,
    (gid, uid): (i64, i64),
    from: NaiveDate,
    to: NaiveDate,
) -> AppResult<i64> {
    Ok(sqlx::query_scalar(
        "SELECT COUNT(DISTINCT occurred_on) FROM transactions \
         WHERE group_id = $1 AND kind = 'expense' AND occurred_on BETWEEN $2 AND $3 \
         AND created_by = $4",
    )
    .bind(gid)
    .bind(from)
    .bind(to)
    .bind(uid)
    .fetch_one(pool)
    .await?)
}

/// Builds this week's three offers from what `uid` recorded in group `gid` in
/// the four weeks before `week_start`.
pub async fn offers(
    pool: &PgPool,
    gid: i64,
    uid: i64,
    week_start: NaiveDate,
) -> AppResult<Vec<Offer>> {
    let me = (gid, uid);
    let from = week_start - Duration::weeks(HISTORY_WEEKS);
    let to = week_start - Duration::days(1);
    let weeks: i64 = sqlx::query_scalar(
        "SELECT COUNT(DISTINCT date_trunc('week', occurred_on)) FROM transactions \
         WHERE group_id = $1 AND kind = 'expense' AND occurred_on BETWEEN $2 AND $3 \
         AND created_by = $4",
    )
    .bind(gid)
    .bind(from)
    .bind(to)
    .bind(uid)
    .fetch_one(pool)
    .await?;
    let weeks = weeks.max(1);

    let top: Vec<(i64, String, String, i64)> = sqlx::query_as(
        "SELECT c.id, c.name, c.icon, SUM(t.amount)::BIGINT FROM transactions t \
         JOIN categories c ON c.id = t.category_id \
         WHERE t.group_id = $1 AND t.kind = 'expense' AND t.occurred_on BETWEEN $2 AND $3 \
         AND t.created_by = $4 \
         GROUP BY c.id ORDER BY SUM(t.amount) DESC, c.id LIMIT 2",
    )
    .bind(gid)
    .bind(from)
    .bind(to)
    .bind(uid)
    .fetch_all(pool)
    .await?;

    let total = expense_sum(pool, me, None, from, to).await?;
    let income: i64 = sqlx::query_scalar(
        "SELECT COALESCE(SUM(amount), 0)::BIGINT FROM transactions \
         WHERE group_id = $1 AND kind = 'income' AND occurred_on BETWEEN $2 AND $3 \
         AND created_by = $4",
    )
    .bind(gid)
    .bind(from)
    .bind(to)
    .bind(uid)
    .fetch_one(pool)
    .await?;
    let has_goals: bool = sqlx::query_scalar(
        "SELECT EXISTS (SELECT 1 FROM goals g WHERE g.group_id = $1 AND \
         (SELECT COALESCE(SUM(e.amount), 0) FROM goal_entries e WHERE e.goal_id = g.id) \
         < g.target_amount)",
    )
    .bind(gid)
    .fetch_one(pool)
    .await?;
    let busy_days = spend_days(pool, me, from, to).await?;

    let category_offer = |(id, name, icon, sum): &(i64, String, String, i64)| {
        let weekly = sum / weeks;
        (weekly >= MIN_CATEGORY_WEEKLY).then(|| Offer {
            kind: Kind::CategoryCap,
            category: Some(CategoryRef {
                id: *id,
                name: name.clone(),
                icon: icon.clone(),
            }),
            target: nice_cap(weekly * 8 / 10),
            baseline: weekly,
            xp: 100,
        })
    };

    let mut candidates: Vec<Offer> = Vec::new();
    if let Some(o) = top.first().and_then(category_offer) {
        candidates.push(o);
    }
    let weekly_total = total / weeks;
    if weeks >= 2 && weekly_total >= MIN_TOTAL_WEEKLY {
        candidates.push(Offer {
            kind: Kind::TotalCap,
            category: None,
            target: nice_cap(weekly_total * 9 / 10),
            baseline: weekly_total,
            xp: 120,
        });
    }
    // Days without spending per week so far, plus one. Without any history
    // there is no "usual": start with 2 days.
    let (free_per_week, no_spend) = if busy_days == 0 {
        (0, 2)
    } else {
        let free = (7 * weeks - busy_days).max(0) / weeks;
        (free, (free + 1).clamp(1, 4))
    };
    candidates.push(Offer {
        kind: Kind::NoSpend,
        category: None,
        target: no_spend,
        baseline: free_per_week,
        xp: 40 + 20 * i32::try_from(no_spend).unwrap_or(1),
    });
    if has_goals {
        let weekly_income = income / weeks;
        candidates.push(Offer {
            kind: Kind::SaveGoal,
            category: None,
            target: nice_saving(weekly_income / 10),
            baseline: 0,
            xp: 80,
        });
    }
    if let Some(o) = top.get(1).and_then(category_offer) {
        candidates.push(o);
    }
    candidates.push(Offer {
        kind: Kind::RecordDays,
        category: None,
        target: RECORD_DAYS_TARGET,
        baseline: 0,
        xp: 70,
    });
    candidates.truncate(3);
    Ok(candidates)
}

/// Progress of a challenge at `today`: (current, won now?, over a cap?).
async fn measure(
    pool: &PgPool,
    user: &User,
    r: &Row,
    today: NaiveDate,
) -> AppResult<(i64, bool, bool)> {
    let (from, to) = week_of(r.week_start);
    let until = today.min(to);
    let kind = Kind::parse(&r.kind);
    let ended = today > to;
    Ok(match kind {
        Kind::CategoryCap | Kind::TotalCap => {
            let category = if kind == Kind::CategoryCap {
                r.category_id
            } else {
                None
            };
            let spent = if kind == Kind::CategoryCap && category.is_none() {
                0
            } else {
                expense_sum(pool, (r.group_id, user.id), category, from, until).await?
            };
            (spent, ended && spent <= r.target, spent > r.target)
        }
        Kind::NoSpend => {
            // Only finished days count (today can still get an expense).
            let last_done = if ended { to } else { today - Duration::days(1) };
            let days = if last_done < from {
                0
            } else {
                let elapsed = (last_done - from).num_days() + 1;
                elapsed - spend_days(pool, (r.group_id, user.id), from, last_done).await?
            };
            (days, days >= r.target, false)
        }
        Kind::SaveGoal => {
            let saved: i64 = sqlx::query_scalar(
                "SELECT COALESCE(SUM(e.amount), 0)::BIGINT FROM goal_entries e \
                 JOIN goals g ON g.id = e.goal_id \
                 WHERE g.group_id = $1 AND e.amount > 0 AND e.created_by = $5 \
                 AND (e.created_at AT TIME ZONE $4)::date BETWEEN $2 AND $3",
            )
            .bind(r.group_id)
            .bind(from)
            .bind(until)
            .bind(&user.timezone)
            .bind(user.id)
            .fetch_one(pool)
            .await?;
            (saved, saved >= r.target, false)
        }
        Kind::RecordDays => {
            let days: i64 = sqlx::query_scalar(
                "SELECT COUNT(*) FROM xp_events WHERE user_id = $1 AND kind = 'day' \
                 AND day BETWEEN $2 AND $3",
            )
            .bind(user.id)
            .bind(from)
            .bind(until)
            .fetch_one(pool)
            .await?;
            (days, days >= r.target, false)
        }
    })
}

/// Loads, measures and (when won or over) settles one challenge.
async fn load(pool: &PgPool, user: &User, r: Row, today: NaiveDate) -> AppResult<Challenge> {
    let (current, won, over) = measure(pool, user, &r, today).await?;
    let (_, end) = week_of(r.week_start);
    let mut status = match r.status.as_str() {
        "won" => Status::Won,
        "lost" => Status::Lost,
        _ => Status::Active,
    };
    if status == Status::Active && (won || today > end) {
        status = if won { Status::Won } else { Status::Lost };
        let settled = sqlx::query(
            "UPDATE challenges SET status = $2, settled_at = now() WHERE id = $1 AND status = 'active'",
        )
        .bind(r.id)
        .bind(if won { "won" } else { "lost" })
        .execute(pool)
        .await?
        .rows_affected()
            == 1;
        if settled && won {
            progress::award_challenge(pool, user.id, r.id, today, r.xp).await?;
        }
    }
    Ok(Challenge {
        id: r.id,
        group_id: r.group_id,
        week_start: r.week_start,
        week_end: end,
        kind: Kind::parse(&r.kind),
        category: match (r.category_id, r.cat_name, r.cat_icon) {
            (Some(id), Some(name), Some(icon)) => Some(CategoryRef { id, name, icon }),
            _ => None,
        },
        target: r.target,
        baseline: r.baseline,
        current,
        xp: r.xp,
        status,
        over,
    })
}

async fn row_for_week(
    pool: &PgPool,
    user_id: i64,
    gid: i64,
    week_start: NaiveDate,
) -> AppResult<Option<Row>> {
    Ok(sqlx::query_as(&format!(
        "{SELECT} WHERE ch.user_id = $1 AND ch.group_id = $2 AND ch.week_start = $3"
    ))
    .bind(user_id)
    .bind(gid)
    .bind(week_start)
    .fetch_optional(pool)
    .await?)
}

async fn current_and_last(
    pool: &PgPool,
    user: &User,
    gid: i64,
    today: NaiveDate,
) -> AppResult<(Option<Challenge>, Option<Challenge>)> {
    let (start, _) = week_of(today);
    let current = match row_for_week(pool, user.id, gid, start).await? {
        Some(r) => Some(load(pool, user, r, today).await?),
        None => None,
    };
    let last = match row_for_week(pool, user.id, gid, start - Duration::weeks(1)).await? {
        Some(r) => Some(load(pool, user, r, today).await?),
        None => None,
    };
    Ok((current, last))
}

/// This week's challenge of `user` in group `gid` (or the three offers) and
/// last week's result. Each group (Personal, family…) has its own.
pub async fn state(
    pool: &PgPool,
    user: &User,
    gid: i64,
    now: DateTime<Utc>,
) -> AppResult<WeekState> {
    let today = period::today_in(&user.timezone, now);
    let (start, end) = week_of(today);
    let (current, last) = current_and_last(pool, user, gid, today).await?;
    let offers = if current.is_none() {
        offers(pool, gid, user.id, start).await?
    } else {
        Vec::new()
    };
    Ok(WeekState {
        week_start: start,
        week_end: end,
        current,
        offers,
        last,
    })
}

/// Picks offer `option` (0..3) for this week in group `gid`.
pub async fn pick(
    pool: &PgPool,
    user: &User,
    gid: i64,
    option: usize,
    now: DateTime<Utc>,
) -> AppResult<Challenge> {
    let today = period::today_in(&user.timezone, now);
    let (start, _) = week_of(today);
    if row_for_week(pool, user.id, gid, start).await?.is_some() {
        return Err(AppError::Validation(Msg::ChallengeAlreadyPicked));
    }
    let offers = offers(pool, gid, user.id, start).await?;
    let Some(o) = offers.get(option) else {
        return Err(AppError::Validation(Msg::ChallengeInvalid));
    };
    let inserted: Option<i64> = sqlx::query_scalar(
        "INSERT INTO challenges (user_id, group_id, week_start, kind, category_id, target, baseline, xp) \
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8) ON CONFLICT (user_id, group_id, week_start) DO NOTHING RETURNING id",
    )
    .bind(user.id)
    .bind(gid)
    .bind(start)
    .bind(o.kind.as_str())
    .bind(o.category.as_ref().map(|c| c.id))
    .bind(o.target)
    .bind(o.baseline)
    .bind(o.xp)
    .fetch_optional(pool)
    .await?;
    if inserted.is_none() {
        return Err(AppError::Validation(Msg::ChallengeAlreadyPicked));
    }
    let row = row_for_week(pool, user.id, gid, start)
        .await?
        .ok_or(AppError::NotFound)?;
    load(pool, user, row, today).await
}

/// One member's week in a shared group: their challenge and how their own
/// spending compares with their usual pace.
#[derive(Debug, Clone, Serialize)]
pub struct MemberWeek {
    pub user_id: i64,
    pub display_name: String,
    pub challenge: Option<Challenge>,
    /// Spent (recorded by them) in this group this week so far.
    pub week_spent: i64,
    /// Their average weekly spending in this group over the 4 weeks before.
    pub usual_weekly: i64,
    /// Spending well ahead of their usual pace for this point in the week.
    pub ahead_of_pace: bool,
}

/// Pace check: more than 25% above the usual share of the week so far, and
/// at least 50rb, so tiny amounts don't raise flags.
pub fn ahead_of_pace(spent: i64, usual_weekly: i64, days_elapsed: i64) -> bool {
    if usual_weekly <= 0 {
        return false;
    }
    let expected = usual_weekly * days_elapsed.clamp(1, 7) / 7;
    spent >= 50_000 && spent * 4 > expected * 5
}

/// Every member of a group with their challenge and spending pace (members
/// of a shared group already see each other's transactions).
pub async fn board(
    pool: &PgPool,
    crypto: &crate::crypto::Crypto,
    gid: i64,
    now: DateTime<Utc>,
) -> AppResult<Vec<MemberWeek>> {
    let members = super::groups::list_members(pool, crypto, gid).await?;
    let mut out = Vec::with_capacity(members.len());
    for m in members {
        let user = super::users::get(pool, crypto, m.user_id).await?;
        let today = period::today_in(&user.timezone, now);
        let (start, _) = week_of(today);
        let (challenge, _) = current_and_last(pool, &user, gid, today).await?;
        let me = (gid, user.id);
        let week_spent = expense_sum(pool, me, None, start, today).await?;
        let usual_weekly = expense_sum(
            pool,
            me,
            None,
            start - Duration::weeks(HISTORY_WEEKS),
            start - Duration::days(1),
        )
        .await?
            / HISTORY_WEEKS;
        let elapsed = (today - start).num_days() + 1;
        out.push(MemberWeek {
            user_id: user.id,
            display_name: m.display_name,
            challenge,
            week_spent,
            usual_weekly,
            ahead_of_pace: ahead_of_pace(week_spent, usual_weekly, elapsed),
        });
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn weeks_start_on_monday() {
        let d: NaiveDate = "2026-12-25".parse().unwrap(); // Friday
        assert_eq!(
            week_of(d),
            ("2026-12-21".parse().unwrap(), "2026-12-27".parse().unwrap())
        );
    }

    #[test]
    fn pace() {
        // Usually 700rb a week = 100rb a day.
        assert!(!ahead_of_pace(200_000, 700_000, 2));
        assert!(ahead_of_pace(260_000, 700_000, 2));
        assert!(!ahead_of_pace(40_000, 70_000, 1));
        assert!(!ahead_of_pace(500_000, 0, 3));
    }

    #[test]
    fn nice_amounts() {
        assert_eq!(nice_cap(367_500), 360_000);
        assert_eq!(nice_cap(3_000), 10_000);
        assert_eq!(nice_saving(120_000), 150_000);
        assert_eq!(nice_saving(0), 50_000);
    }
}

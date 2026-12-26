//! Recurring transactions: bills, subscriptions and salary that repeat weekly,
//! monthly or yearly. The scheduler (`telegram::recurring`) records them on
//! their due date, or announces them with a "record" button.

use chrono::{DateTime, Datelike, Days, Months, NaiveDate, Utc};
use serde::{Deserialize, Serialize};
use sqlx::{FromRow, PgPool};

use super::{
    transactions::{
        self, check_category, check_wallet, validate_amount, CategoryBrief, DeletedVia, NewTx,
        TxView, WalletBrief,
    },
    types::{Frequency, Source, TxKind},
};
use crate::{
    crypto::Crypto,
    error::{AppError, AppResult},
    i18n::Msg,
};

const NOTE_MAX_CHARS: usize = 200;
/// Missed occurrences caught up in one pass (e.g. after downtime).
pub const MAX_CATCH_UP: usize = 24;

#[derive(Debug, Clone, Serialize)]
pub struct Recurring {
    pub id: i64,
    pub kind: TxKind,
    pub amount: i64,
    pub note: String,
    pub category: Option<CategoryBrief>,
    /// `None` = the group's main wallet.
    pub wallet: Option<WalletBrief>,
    pub frequency: Frequency,
    pub day: i16,
    pub month: Option<i16>,
    pub next_on: NaiveDate,
    pub auto_record: bool,
    pub remind_before: i16,
    pub active: bool,
    pub created_by: i64,
    pub created_at: DateTime<Utc>,
    /// Date of the last occurrence recorded as a transaction.
    pub last_recorded_on: Option<NaiveDate>,
    /// Total number of payments of an installment plan (`None` = open-ended).
    pub installments: Option<i32>,
    /// Payments made before the plan was added here.
    pub installments_before: i32,
    /// Payments made so far: those before tracking plus the recorded ones.
    pub installments_paid: i32,
}

#[derive(Debug, Clone, Deserialize)]
pub struct RecurringInput {
    pub kind: TxKind,
    pub amount: i64,
    pub note: String,
    #[serde(default)]
    pub category_id: Option<i64>,
    #[serde(default)]
    pub wallet_id: Option<i64>,
    pub frequency: Frequency,
    /// The next due date; its day (and month for yearly) becomes the schedule.
    pub next_on: NaiveDate,
    #[serde(default = "yes")]
    pub auto_record: bool,
    #[serde(default = "one")]
    pub remind_before: i16,
    #[serde(default = "yes")]
    pub active: bool,
    #[serde(default)]
    pub installments: Option<i32>,
    /// Payments already made before the plan was added here.
    #[serde(default)]
    pub installments_before: i32,
}

fn yes() -> bool {
    true
}
fn one() -> i16 {
    1
}

#[derive(FromRow)]
struct Row {
    id: i64,
    kind: String,
    amount: i64,
    note: String,
    category_id: Option<i64>,
    category_name: Option<String>,
    category_icon: Option<String>,
    category_color: Option<String>,
    wallet_id: Option<i64>,
    wallet_name: Option<String>,
    frequency: String,
    day: i16,
    month: Option<i16>,
    next_on: NaiveDate,
    auto_record: bool,
    remind_before: i16,
    active: bool,
    created_by: i64,
    created_at: DateTime<Utc>,
    last_recorded_on: Option<NaiveDate>,
    installments: Option<i32>,
    installments_before: i32,
    installments_paid: i32,
}

const SELECT: &str = "SELECT r.id, r.kind, r.amount, r.note, r.category_id, \
     c.name AS category_name, c.icon AS category_icon, c.color AS category_color, \
     r.wallet_id, w.name AS wallet_name, r.frequency, r.day, r.month, r.next_on, \
     r.auto_record, r.remind_before, r.active, r.created_by, r.created_at, \
     (SELECT max(t.occurred_on) FROM transactions t WHERE t.recurring_id = r.id) \
       AS last_recorded_on, r.installments, r.installments_before, \
     r.installments_before + (SELECT count(*)::int FROM transactions t WHERE t.recurring_id = r.id) \
       AS installments_paid \
     FROM recurring r \
     LEFT JOIN categories c ON c.id = r.category_id \
     LEFT JOIN wallets w ON w.id = r.wallet_id";

impl Row {
    fn into_recurring(self) -> AppResult<Recurring> {
        let bad =
            |what: &str| AppError::Internal(anyhow::anyhow!("recurring {}: bad {what}", self.id));
        Ok(Recurring {
            id: self.id,
            kind: self.kind.parse().map_err(|_| bad("kind"))?,
            amount: self.amount,
            note: self.note.clone(),
            category: match (self.category_id, self.category_name.clone()) {
                (Some(id), Some(name)) => Some(CategoryBrief {
                    id,
                    name,
                    icon: self.category_icon.clone().unwrap_or_default(),
                    color: self.category_color.clone().unwrap_or_default(),
                }),
                _ => None,
            },
            wallet: match (self.wallet_id, self.wallet_name.clone()) {
                (Some(id), Some(name)) => Some(WalletBrief { id, name }),
                _ => None,
            },
            frequency: self.frequency.parse().map_err(|_| bad("frequency"))?,
            day: self.day,
            month: self.month,
            next_on: self.next_on,
            auto_record: self.auto_record,
            remind_before: self.remind_before,
            active: self.active,
            created_by: self.created_by,
            created_at: self.created_at,
            last_recorded_on: self.last_recorded_on,
            installments: self.installments,
            installments_before: self.installments_before,
            installments_paid: self.installments_paid,
        })
    }
}

// ---- schedule arithmetic ----

/// `day` in `year`/`month`, clamped to the month's last day.
fn clamp_date(year: i32, month: u32, day: u32) -> NaiveDate {
    let first = NaiveDate::from_ymd_opt(year, month, 1).expect("valid month");
    let last = first
        .checked_add_months(Months::new(1))
        .and_then(|d| d.pred_opt())
        .expect("valid date");
    first
        .with_day(day.min(last.day()))
        .expect("clamped day is valid")
}

/// The schedule anchor of a due date: (day, month).
pub fn anchor(freq: Frequency, date: NaiveDate) -> (i16, Option<i16>) {
    match freq {
        Frequency::Weekly => (date.weekday().number_from_monday() as i16, None),
        Frequency::Monthly => (date.day() as i16, None),
        Frequency::Yearly => (date.day() as i16, Some(date.month() as i16)),
    }
}

/// The occurrence after `current`.
pub fn advance(freq: Frequency, day: i16, current: NaiveDate) -> NaiveDate {
    let day = day.clamp(1, 31) as u32;
    match freq {
        Frequency::Weekly => current + Days::new(7),
        Frequency::Monthly => {
            let next = current
                .with_day(1)
                .and_then(|d| d.checked_add_months(Months::new(1)))
                .expect("valid date");
            clamp_date(next.year(), next.month(), day)
        }
        Frequency::Yearly => clamp_date(current.year() + 1, current.month(), day),
    }
}

/// Occurrences of a schedule from `next_on` up to and including `to`.
pub fn occurrences(freq: Frequency, day: i16, next_on: NaiveDate, to: NaiveDate) -> Vec<NaiveDate> {
    let mut out = Vec::new();
    let mut d = next_on;
    while d <= to && out.len() < 400 {
        out.push(d);
        d = advance(freq, day, d);
    }
    out
}

/// First monthly due date on `day` strictly after `today`.
pub fn next_monthly_after(day: i16, today: NaiveDate) -> NaiveDate {
    let this = clamp_date(today.year(), today.month(), day.clamp(1, 31) as u32);
    if this > today {
        this
    } else {
        advance(Frequency::Monthly, day, this)
    }
}

/// First date with ISO weekday `weekday` (1 = Monday) strictly after `today`.
pub fn next_weekday_after(weekday: u32, today: NaiveDate) -> NaiveDate {
    let now = today.weekday().number_from_monday();
    let ahead = (weekday + 7 - now) % 7;
    today + Days::new(if ahead == 0 { 7 } else { ahead } as u64)
}

// ---- storage ----

fn clean(input: &RecurringInput) -> AppResult<String> {
    validate_amount(input.amount)?;
    let note = input.note.trim().to_string();
    if note.is_empty() || note.chars().count() > NOTE_MAX_CHARS {
        return Err(AppError::Validation(Msg::RecurringNote));
    }
    if !(0..=7).contains(&input.remind_before) {
        return Err(AppError::Validation(Msg::RecurringRemind));
    }
    let before_ok = match input.installments {
        Some(n) => (1..=600).contains(&n) && (0..n).contains(&input.installments_before),
        None => input.installments_before == 0,
    };
    if !before_ok {
        return Err(AppError::Validation(Msg::RecurringInstallments));
    }
    Ok(note)
}

async fn check_refs(pool: &PgPool, gid: i64, input: &RecurringInput) -> AppResult<()> {
    let mut conn = pool.acquire().await?;
    if let Some(cid) = input.category_id {
        check_category(&mut conn, gid, cid, input.kind).await?;
    }
    if let Some(wid) = input.wallet_id {
        check_wallet(&mut conn, gid, wid).await?;
    }
    Ok(())
}

pub async fn list(pool: &PgPool, gid: i64) -> AppResult<Vec<Recurring>> {
    let rows: Vec<Row> = sqlx::query_as(&format!(
        "{SELECT} WHERE r.group_id = $1 ORDER BY r.active DESC, r.next_on, r.id"
    ))
    .bind(gid)
    .fetch_all(pool)
    .await?;
    rows.into_iter().map(Row::into_recurring).collect()
}

pub async fn get(pool: &PgPool, gid: i64, id: i64) -> AppResult<Recurring> {
    let row: Option<Row> = sqlx::query_as(&format!("{SELECT} WHERE r.group_id = $1 AND r.id = $2"))
        .bind(gid)
        .bind(id)
        .fetch_optional(pool)
        .await?;
    row.ok_or(AppError::NotFound)?.into_recurring()
}

/// Group of a recurring item (for bot callbacks), if it exists.
pub async fn group_of(pool: &PgPool, id: i64) -> AppResult<Option<i64>> {
    Ok(
        sqlx::query_scalar("SELECT group_id FROM recurring WHERE id = $1")
            .bind(id)
            .fetch_optional(pool)
            .await?,
    )
}

pub async fn create(
    pool: &PgPool,
    gid: i64,
    user_id: i64,
    input: RecurringInput,
) -> AppResult<Recurring> {
    let note = clean(&input)?;
    check_refs(pool, gid, &input).await?;
    let (day, month) = anchor(input.frequency, input.next_on);
    let id: i64 = sqlx::query_scalar(
        "INSERT INTO recurring (group_id, kind, amount, category_id, wallet_id, note, frequency, \
         day, month, next_on, auto_record, remind_before, active, created_by, installments, \
         installments_before) \
         VALUES ($1,$2,$3,$4,$5,$6,$7,$8,$9,$10,$11,$12,$13,$14,$15,$16) RETURNING id",
    )
    .bind(gid)
    .bind(input.kind.as_str())
    .bind(input.amount)
    .bind(input.category_id)
    .bind(input.wallet_id)
    .bind(&note)
    .bind(input.frequency.as_str())
    .bind(day)
    .bind(month)
    .bind(input.next_on)
    .bind(input.auto_record)
    .bind(input.remind_before)
    .bind(input.active)
    .bind(user_id)
    .bind(input.installments)
    .bind(input.installments_before)
    .fetch_one(pool)
    .await?;
    get(pool, gid, id).await
}

pub async fn update(
    pool: &PgPool,
    gid: i64,
    id: i64,
    input: RecurringInput,
) -> AppResult<Recurring> {
    let note = clean(&input)?;
    check_refs(pool, gid, &input).await?;
    let (day, month) = anchor(input.frequency, input.next_on);
    let res = sqlx::query(
        "UPDATE recurring SET kind = $3, amount = $4, category_id = $5, wallet_id = $6, \
         note = $7, frequency = $8, day = $9, month = $10, next_on = $11, auto_record = $12, \
         remind_before = $13, active = $14, installments = $15, installments_before = $16, \
         reminded_for = CASE WHEN next_on = $11 THEN reminded_for END \
         WHERE group_id = $1 AND id = $2",
    )
    .bind(gid)
    .bind(id)
    .bind(input.kind.as_str())
    .bind(input.amount)
    .bind(input.category_id)
    .bind(input.wallet_id)
    .bind(&note)
    .bind(input.frequency.as_str())
    .bind(day)
    .bind(month)
    .bind(input.next_on)
    .bind(input.auto_record)
    .bind(input.remind_before)
    .bind(input.active)
    .bind(input.installments)
    .bind(input.installments_before)
    .execute(pool)
    .await?;
    if res.rows_affected() == 0 {
        return Err(AppError::NotFound);
    }
    finish_if_paid_off(pool, id).await?;
    get(pool, gid, id).await
}

/// Deletes the schedule; transactions it already recorded stay.
pub async fn delete(pool: &PgPool, gid: i64, id: i64) -> AppResult<()> {
    let res = sqlx::query("DELETE FROM recurring WHERE group_id = $1 AND id = $2")
        .bind(gid)
        .bind(id)
        .execute(pool)
        .await?;
    if res.rows_affected() == 0 {
        return Err(AppError::NotFound);
    }
    Ok(())
}

/// Records the occurrence on `date` as a transaction. `None` when that
/// occurrence was already recorded.
pub async fn record_occurrence(
    pool: &PgPool,
    crypto: &Crypto,
    r: &Recurring,
    gid: i64,
    date: NaiveDate,
    user_id: i64,
) -> AppResult<Option<TxView>> {
    let done: bool = sqlx::query_scalar(
        "SELECT EXISTS (SELECT 1 FROM transactions WHERE recurring_id = $1 AND occurred_on = $2)",
    )
    .bind(r.id)
    .bind(date)
    .fetch_one(pool)
    .await?;
    if done {
        return Ok(None);
    }
    let tx = transactions::create(
        pool,
        crypto,
        gid,
        NewTx {
            kind: r.kind,
            amount: r.amount,
            category_id: r.category.as_ref().map(|c| c.id),
            wallet_id: r.wallet.as_ref().map(|w| w.id),
            note: r.note.clone(),
            occurred_on: date,
            source: Source::Web,
            created_by: user_id,
        },
    )
    .await?;
    let linked = sqlx::query("UPDATE transactions SET recurring_id = $1 WHERE id = $2")
        .bind(r.id)
        .bind(tx.id)
        .execute(pool)
        .await;
    if let Err(e) = linked {
        // Recorded concurrently: keep the first one.
        transactions::delete(pool, gid, tx.id, None, DeletedVia::System).await?;
        if e.as_database_error().and_then(|d| d.constraint()) == Some("transactions_recurring_once")
        {
            return Ok(None);
        }
        return Err(e.into());
    }
    Ok(Some(tx))
}

/// Pays the pending occurrence (`r.next_on`): records it as a transaction on
/// `date`, moves the schedule on, and ends a paid-off installment plan.
pub async fn settle(
    pool: &PgPool,
    crypto: &Crypto,
    gid: i64,
    r: &Recurring,
    date: NaiveDate,
    user_id: i64,
) -> AppResult<Option<TxView>> {
    let tx = record_occurrence(pool, crypto, r, gid, date, user_id).await?;
    // Only move on from the occurrence that was read (no double advance when
    // two payments race).
    sqlx::query("UPDATE recurring SET next_on = $3 WHERE id = $1 AND next_on = $2")
        .bind(r.id)
        .bind(r.next_on)
        .bind(advance(r.frequency, r.day, r.next_on))
        .execute(pool)
        .await?;
    finish_if_paid_off(pool, r.id).await?;
    Ok(tx)
}

/// Ends an installment plan once every payment is made.
async fn finish_if_paid_off(pool: &PgPool, id: i64) -> AppResult<()> {
    sqlx::query(
        "UPDATE recurring r SET active = FALSE WHERE r.id = $1 AND r.active \
         AND r.installments IS NOT NULL AND r.installments_before + \
         (SELECT count(*) FROM transactions t WHERE t.recurring_id = r.id) >= r.installments",
    )
    .bind(id)
    .execute(pool)
    .await?;
    Ok(())
}

/// "Pay" from the web: records the pending occurrence (on its due date, or
/// today when paid early) and moves the schedule on.
pub async fn record_now(
    pool: &PgPool,
    crypto: &Crypto,
    gid: i64,
    id: i64,
    user_id: i64,
    today: NaiveDate,
) -> AppResult<(Recurring, Option<TxView>)> {
    let r = get(pool, gid, id).await?;
    if !r.active {
        return Err(AppError::NotFound);
    }
    let tx = settle(pool, crypto, gid, &r, r.next_on.min(today), user_id).await?;
    Ok((get(pool, gid, id).await?, tx))
}

/// Skips the pending occurrence without recording anything.
pub async fn skip(pool: &PgPool, gid: i64, id: i64) -> AppResult<Recurring> {
    let r = get(pool, gid, id).await?;
    if !r.active {
        return Err(AppError::NotFound);
    }
    sqlx::query("UPDATE recurring SET next_on = $3 WHERE id = $1 AND next_on = $2")
        .bind(r.id)
        .bind(r.next_on)
        .bind(advance(r.frequency, r.day, r.next_on))
        .execute(pool)
        .await?;
    get(pool, gid, id).await
}

/// Marks the due-date announcement of `date` as sent (once per occurrence).
pub async fn claim_announcement(pool: &PgPool, id: i64, date: NaiveDate) -> AppResult<bool> {
    let res = sqlx::query(
        "UPDATE recurring SET announced_for = $2 \
         WHERE id = $1 AND announced_for IS DISTINCT FROM $2",
    )
    .bind(id)
    .bind(date)
    .execute(pool)
    .await?;
    Ok(res.rows_affected() == 1)
}

pub async fn set_next(pool: &PgPool, id: i64, next_on: NaiveDate) -> AppResult<()> {
    sqlx::query("UPDATE recurring SET next_on = $2 WHERE id = $1")
        .bind(id)
        .bind(next_on)
        .execute(pool)
        .await?;
    Ok(())
}

/// Marks the heads-up for the occurrence on `date` as sent.
pub async fn claim_heads_up(pool: &PgPool, id: i64, date: NaiveDate) -> AppResult<bool> {
    let res = sqlx::query(
        "UPDATE recurring SET reminded_for = $2 \
         WHERE id = $1 AND reminded_for IS DISTINCT FROM $2",
    )
    .bind(id)
    .bind(date)
    .execute(pool)
    .await?;
    Ok(res.rows_affected() == 1)
}

/// A due or upcoming schedule for the scheduler: (id, group id, creator).
pub async fn scheduler_candidates(
    pool: &PgPool,
    until: NaiveDate,
) -> AppResult<Vec<(i64, i64, i64)>> {
    Ok(sqlx::query_as(
        "SELECT id, group_id, created_by FROM recurring \
         WHERE active AND next_on - remind_before <= $1 ORDER BY id",
    )
    .bind(until)
    .fetch_all(pool)
    .await?)
}

/// Recurring expenses of a group still to pay up to `to` (inclusive): unpaid
/// overdue ones and upcoming ones, capped by the installments left.
pub async fn upcoming_expense(pool: &PgPool, gid: i64, to: NaiveDate) -> AppResult<i64> {
    let items = list(pool, gid).await?;
    let mut total = 0i64;
    for r in items
        .iter()
        .filter(|r| r.active && r.kind == TxKind::Expense)
    {
        let mut n = occurrences(r.frequency, r.day, r.next_on, to).len() as i64;
        if let Some(total) = r.installments {
            n = n.min(i64::from((total - r.installments_paid).max(0)));
        }
        total = total.saturating_add(r.amount.saturating_mul(n));
    }
    Ok(total)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn d(y: i32, m: u32, day: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(y, m, day).unwrap()
    }

    #[test]
    fn monthly_clamps_to_month_end_and_recovers() {
        assert_eq!(
            advance(Frequency::Monthly, 31, d(2026, 1, 31)),
            d(2026, 2, 28)
        );
        assert_eq!(
            advance(Frequency::Monthly, 31, d(2026, 2, 28)),
            d(2026, 3, 31)
        );
        assert_eq!(
            advance(Frequency::Monthly, 15, d(2026, 12, 15)),
            d(2027, 1, 15)
        );
    }

    #[test]
    fn weekly_and_yearly() {
        assert_eq!(
            advance(Frequency::Weekly, 1, d(2026, 12, 21)),
            d(2026, 12, 28)
        );
        assert_eq!(
            advance(Frequency::Yearly, 29, d(2028, 2, 29)),
            d(2029, 2, 28)
        );
        assert_eq!(anchor(Frequency::Weekly, d(2026, 12, 25)), (5, None));
        assert_eq!(anchor(Frequency::Yearly, d(2026, 8, 17)), (17, Some(8)));
    }

    #[test]
    fn next_after_today() {
        assert_eq!(next_monthly_after(15, d(2026, 12, 15)), d(2027, 1, 15));
        assert_eq!(next_monthly_after(25, d(2026, 12, 15)), d(2026, 12, 25));
        assert_eq!(next_monthly_after(31, d(2027, 2, 3)), d(2027, 2, 28));
        // 2026-12-25 is a Friday.
        assert_eq!(next_weekday_after(1, d(2026, 12, 25)), d(2026, 12, 28));
        assert_eq!(next_weekday_after(5, d(2026, 12, 25)), d(2027, 1, 1));
    }

    #[test]
    fn occurrences_in_range() {
        let v = occurrences(Frequency::Weekly, 1, d(2026, 12, 7), d(2026, 12, 31));
        assert_eq!(v.len(), 4);
    }
}

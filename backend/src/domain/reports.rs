use chrono::{Duration, NaiveDate};
use serde::Serialize;
use sqlx::{FromRow, PgPool};

use super::{
    period::{self, Period},
    types::TxKind,
};
use crate::{
    error::{AppError, AppResult},
    i18n::Msg,
};

pub const MAX_DAILY_DAYS: i64 = 366;

#[derive(Debug, Clone, Copy, Serialize)]
pub struct Totals {
    pub income: i64,
    pub expense: i64,
    pub net: i64,
}

#[derive(Debug, Clone, Serialize, FromRow)]
pub struct CategoryTotal {
    pub category_id: Option<i64>,
    pub name: String,
    pub icon: String,
    pub color: String,
    pub total: i64,
}

#[derive(Debug, Clone, Serialize, FromRow)]
pub struct DailyTotal {
    pub date: NaiveDate,
    pub total: i64,
}

/// `from <= to`, and (when `max_days` is given) at most that many days inclusive.
pub fn validate_range(from: NaiveDate, to: NaiveDate, max_days: Option<i64>) -> AppResult<()> {
    let days = (to - from).num_days() + 1;
    if days < 1 || max_days.is_some_and(|max| days > max) {
        return Err(AppError::Validation(Msg::InvalidDateRange));
    }
    Ok(())
}

#[derive(Debug, Clone, Copy, Serialize)]
pub struct PeriodTotals {
    pub from: NaiveDate,
    pub to: NaiveDate,
    pub income: i64,
    pub expense: i64,
}

pub const MAX_TREND_PERIODS: u32 = 24;

/// Income and expense of the `periods` monthly periods ending with the one
/// containing `until`, oldest first.
pub async fn trend(
    pool: &PgPool,
    gid: i64,
    until: NaiveDate,
    start_day: u32,
    periods: u32,
) -> AppResult<Vec<PeriodTotals>> {
    if !(1..=MAX_TREND_PERIODS).contains(&periods) {
        return Err(AppError::Validation(Msg::InvalidDateRange));
    }
    let mut ranges = Vec::new();
    let mut day = until;
    for _ in 0..periods {
        let (from, to) = period::range(Period::Month, day, start_day);
        ranges.push((from, to));
        day = from - Duration::days(1);
    }
    ranges.reverse();
    let mut out = Vec::with_capacity(ranges.len());
    for (from, to) in ranges {
        let t = totals(pool, gid, from, to).await?;
        out.push(PeriodTotals {
            from,
            to,
            income: t.income,
            expense: t.expense,
        });
    }
    Ok(out)
}

pub async fn totals(pool: &PgPool, gid: i64, from: NaiveDate, to: NaiveDate) -> AppResult<Totals> {
    let (income, expense): (i64, i64) = sqlx::query_as(
        "SELECT COALESCE(SUM(amount) FILTER (WHERE kind = 'income'), 0)::BIGINT, \
                COALESCE(SUM(amount) FILTER (WHERE kind = 'expense'), 0)::BIGINT \
         FROM transactions WHERE group_id = $1 AND occurred_on BETWEEN $2 AND $3",
    )
    .bind(gid)
    .bind(from)
    .bind(to)
    .fetch_one(pool)
    .await?;
    Ok(Totals {
        income,
        expense,
        net: income.saturating_sub(expense),
    })
}

pub async fn by_category(
    pool: &PgPool,
    gid: i64,
    kind: TxKind,
    from: NaiveDate,
    to: NaiveDate,
) -> AppResult<Vec<CategoryTotal>> {
    let rows = sqlx::query_as(
        "SELECT t.category_id, \
                COALESCE(c.name, 'Tanpa kategori') AS name, \
                COALESCE(c.icon, '❔') AS icon, \
                COALESCE(c.color, '#94a3b8') AS color, \
                COALESCE(SUM(t.amount), 0)::BIGINT AS total \
         FROM transactions t LEFT JOIN categories c ON c.id = t.category_id \
         WHERE t.group_id = $1 AND t.kind = $2 AND t.occurred_on BETWEEN $3 AND $4 \
         GROUP BY t.category_id, c.name, c.icon, c.color \
         ORDER BY total DESC, name",
    )
    .bind(gid)
    .bind(kind.as_str())
    .bind(from)
    .bind(to)
    .fetch_all(pool)
    .await?;
    Ok(rows)
}

pub async fn daily(
    pool: &PgPool,
    gid: i64,
    kind: TxKind,
    from: NaiveDate,
    to: NaiveDate,
) -> AppResult<Vec<DailyTotal>> {
    let rows = sqlx::query_as(
        "SELECT d.day AS date, COALESCE(SUM(t.amount), 0)::BIGINT AS total \
         FROM (SELECT ($3::date + n) AS day \
               FROM generate_series(0, $4::date - $3::date) AS n) AS d \
         LEFT JOIN transactions t \
           ON t.group_id = $1 AND t.kind = $2 AND t.occurred_on = d.day \
         GROUP BY d.day ORDER BY d.day",
    )
    .bind(gid)
    .bind(kind.as_str())
    .bind(from)
    .bind(to)
    .fetch_all(pool)
    .await?;
    Ok(rows)
}

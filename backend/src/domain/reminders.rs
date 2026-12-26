//! Bookkeeping for scheduled bot messages (daily reminder, weekly summary).
//! Each send is "claimed" with a conditional UPDATE so it happens at most
//! once per user per local day, even with several instances running.

use chrono::NaiveDate;
use sqlx::PgPool;

use crate::error::AppResult;

/// Ids of Telegram users with at least one scheduled message turned on.
pub async fn candidates(pool: &PgPool) -> AppResult<Vec<i64>> {
    Ok(sqlx::query_scalar(
        "SELECT u.id FROM users u WHERE (u.reminder_enabled OR u.weekly_summary) \
         AND (u.telegram_id_enc IS NOT NULL \
              OR EXISTS (SELECT 1 FROM push_subscriptions p WHERE p.user_id = u.id)) \
         ORDER BY u.id",
    )
    .fetch_all(pool)
    .await?)
}

/// Marks today's reminder as handled; `false` if it already was.
pub async fn claim_reminder(pool: &PgPool, user_id: i64, today: NaiveDate) -> AppResult<bool> {
    Ok(sqlx::query(
        "UPDATE users SET last_reminder_on = $2 \
         WHERE id = $1 AND last_reminder_on IS DISTINCT FROM $2",
    )
    .bind(user_id)
    .bind(today)
    .execute(pool)
    .await?
    .rows_affected()
        == 1)
}

/// Marks this week's summary as handled; `false` if it already was.
pub async fn claim_weekly(pool: &PgPool, user_id: i64, today: NaiveDate) -> AppResult<bool> {
    Ok(sqlx::query(
        "UPDATE users SET last_weekly_on = $2 \
         WHERE id = $1 AND last_weekly_on IS DISTINCT FROM $2",
    )
    .bind(user_id)
    .bind(today)
    .execute(pool)
    .await?
    .rows_affected()
        == 1)
}

/// Marks the insights of the period starting `period_start` as sent; `false` if they were.
pub async fn claim_insight(
    pool: &PgPool,
    user_id: i64,
    period_start: NaiveDate,
) -> AppResult<bool> {
    Ok(sqlx::query(
        "UPDATE users SET last_insight_on = $2 \
         WHERE id = $1 AND last_insight_on IS DISTINCT FROM $2",
    )
    .bind(user_id)
    .bind(period_start)
    .execute(pool)
    .await?
    .rows_affected()
        == 1)
}

/// Whether the user recorded anything dated `day`, in any group.
pub async fn recorded_on(pool: &PgPool, user_id: i64, day: NaiveDate) -> AppResult<bool> {
    Ok(sqlx::query_scalar(
        "SELECT EXISTS (SELECT 1 FROM transactions WHERE created_by = $1 AND occurred_on = $2)",
    )
    .bind(user_id)
    .bind(day)
    .fetch_one(pool)
    .await?)
}

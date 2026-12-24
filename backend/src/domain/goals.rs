//! Savings goals: a target amount the group saves towards, with deposits and
//! withdrawals recorded as entries. Goals are tracked separately from wallets.

use chrono::{DateTime, NaiveDate, Utc};
use serde::{Deserialize, Serialize};
use sqlx::{FromRow, PgPool};

use super::transactions::MAX_AMOUNT;
use crate::{
    error::{AppError, AppResult},
    i18n::Msg,
};

pub const MAX_NAME_CHARS: usize = 60;
pub const MAX_NOTE_CHARS: usize = 200;
const MAX_ICON_BYTES: usize = 16;

#[derive(Debug, Clone, Serialize, FromRow)]
pub struct Goal {
    pub id: i64,
    pub name: String,
    pub icon: String,
    pub target_amount: i64,
    pub saved_amount: i64,
    pub deadline: Option<NaiveDate>,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct GoalInput {
    pub name: String,
    #[serde(default)]
    pub icon: Option<String>,
    pub target_amount: i64,
    #[serde(default)]
    pub deadline: Option<NaiveDate>,
}

#[derive(Debug, Clone, Serialize, FromRow)]
pub struct GoalEntry {
    pub id: i64,
    pub amount: i64,
    pub note: String,
    pub created_at: DateTime<Utc>,
}

const SELECT: &str = "SELECT g.id, g.name, g.icon, g.target_amount, \
     COALESCE((SELECT SUM(e.amount) FROM goal_entries e WHERE e.goal_id = g.id), 0)::BIGINT \
       AS saved_amount, \
     g.deadline, g.created_at FROM goals g";

struct Clean {
    name: String,
    icon: Option<String>,
}

fn clean(input: &GoalInput) -> AppResult<Clean> {
    let name = input.name.trim().to_string();
    let len = name.chars().count();
    if len == 0 || len > MAX_NAME_CHARS {
        return Err(AppError::Validation(Msg::GoalNameLength));
    }
    if input.target_amount <= 0 || input.target_amount > MAX_AMOUNT {
        return Err(AppError::Validation(Msg::GoalTarget));
    }
    let icon = input
        .icon
        .as_deref()
        .map(str::trim)
        .filter(|i| !i.is_empty())
        .map(str::to_string);
    if icon.as_ref().is_some_and(|i| i.len() > MAX_ICON_BYTES) {
        return Err(AppError::Validation(Msg::IconTooLong));
    }
    Ok(Clean { name, icon })
}

fn map_unique(e: sqlx::Error) -> AppError {
    if let sqlx::Error::Database(db) = &e {
        if db.code().as_deref() == Some("23505") && db.constraint() == Some("goals_name_uq") {
            return AppError::Validation(Msg::GoalNameTaken);
        }
    }
    e.into()
}

/// Unfinished goals first (closest deadline first), then reached ones.
pub async fn list(pool: &PgPool, gid: i64) -> AppResult<Vec<Goal>> {
    let mut goals: Vec<Goal> = sqlx::query_as(&format!(
        "{SELECT} WHERE g.group_id = $1 ORDER BY g.deadline NULLS LAST, g.created_at, g.id"
    ))
    .bind(gid)
    .fetch_all(pool)
    .await?;
    goals.sort_by_key(|g| g.saved_amount >= g.target_amount);
    Ok(goals)
}

pub async fn get(pool: &PgPool, gid: i64, id: i64) -> AppResult<Goal> {
    Ok(
        sqlx::query_as(&format!("{SELECT} WHERE g.group_id = $1 AND g.id = $2"))
            .bind(gid)
            .bind(id)
            .fetch_one(pool)
            .await?,
    )
}

/// Case-insensitive lookup by name (used by the bot).
pub async fn find_by_name(pool: &PgPool, gid: i64, name: &str) -> AppResult<Option<Goal>> {
    Ok(sqlx::query_as(&format!(
        "{SELECT} WHERE g.group_id = $1 AND lower(g.name) = lower($2)"
    ))
    .bind(gid)
    .bind(name.trim())
    .fetch_optional(pool)
    .await?)
}

pub async fn create(pool: &PgPool, gid: i64, user_id: i64, input: GoalInput) -> AppResult<Goal> {
    let c = clean(&input)?;
    let id: i64 = sqlx::query_scalar(
        "INSERT INTO goals (group_id, name, icon, target_amount, deadline, created_by) \
         VALUES ($1, $2, COALESCE($3, '🎯'), $4, $5, $6) RETURNING id",
    )
    .bind(gid)
    .bind(&c.name)
    .bind(&c.icon)
    .bind(input.target_amount)
    .bind(input.deadline)
    .bind(user_id)
    .fetch_one(pool)
    .await
    .map_err(map_unique)?;
    get(pool, gid, id).await
}

pub async fn update(pool: &PgPool, gid: i64, id: i64, input: GoalInput) -> AppResult<Goal> {
    let c = clean(&input)?;
    let res = sqlx::query(
        "UPDATE goals SET name = $3, icon = COALESCE($4, icon), target_amount = $5, \
         deadline = $6 WHERE group_id = $1 AND id = $2",
    )
    .bind(gid)
    .bind(id)
    .bind(&c.name)
    .bind(&c.icon)
    .bind(input.target_amount)
    .bind(input.deadline)
    .execute(pool)
    .await
    .map_err(map_unique)?;
    if res.rows_affected() == 0 {
        return Err(AppError::NotFound);
    }
    get(pool, gid, id).await
}

pub async fn delete(pool: &PgPool, gid: i64, id: i64) -> AppResult<()> {
    let res = sqlx::query("DELETE FROM goals WHERE group_id = $1 AND id = $2")
        .bind(gid)
        .bind(id)
        .execute(pool)
        .await?;
    if res.rows_affected() == 0 {
        return Err(AppError::NotFound);
    }
    Ok(())
}

/// Adds a deposit (`amount > 0`) or withdrawal (`amount < 0`). A withdrawal
/// cannot take the saved amount below zero.
pub async fn add_entry(
    pool: &PgPool,
    gid: i64,
    goal_id: i64,
    user_id: i64,
    amount: i64,
    note: &str,
) -> AppResult<Goal> {
    if amount == 0 || amount.unsigned_abs() > MAX_AMOUNT.unsigned_abs() {
        return Err(AppError::Validation(Msg::EntryAmount));
    }
    let note = note.trim();
    if note.chars().count() > MAX_NOTE_CHARS {
        return Err(AppError::Validation(Msg::NoteTooLong));
    }
    let mut tx = pool.begin().await?;
    // Lock the goal so two withdrawals cannot both pass the balance check.
    let found: Option<i64> =
        sqlx::query_scalar("SELECT id FROM goals WHERE group_id = $1 AND id = $2 FOR UPDATE")
            .bind(gid)
            .bind(goal_id)
            .fetch_optional(&mut *tx)
            .await?;
    if found.is_none() {
        return Err(AppError::NotFound);
    }
    if amount < 0 {
        let saved: i64 = sqlx::query_scalar(
            "SELECT COALESCE(SUM(amount), 0)::BIGINT FROM goal_entries WHERE goal_id = $1",
        )
        .bind(goal_id)
        .fetch_one(&mut *tx)
        .await?;
        if saved + amount < 0 {
            return Err(AppError::Validation(Msg::WithdrawTooMuch));
        }
    }
    sqlx::query(
        "INSERT INTO goal_entries (goal_id, amount, note, created_by) VALUES ($1, $2, $3, $4)",
    )
    .bind(goal_id)
    .bind(amount)
    .bind(note)
    .bind(user_id)
    .execute(&mut *tx)
    .await?;
    tx.commit().await?;
    get(pool, gid, goal_id).await
}

/// Newest first.
pub async fn entries(pool: &PgPool, gid: i64, goal_id: i64) -> AppResult<Vec<GoalEntry>> {
    get(pool, gid, goal_id).await?;
    Ok(sqlx::query_as(
        "SELECT id, amount, note, created_at FROM goal_entries \
         WHERE goal_id = $1 ORDER BY created_at DESC, id DESC LIMIT 100",
    )
    .bind(goal_id)
    .fetch_all(pool)
    .await?)
}

/// Removes an entry (to fix a mistake). Refused when it would leave the goal
/// with a negative saved amount (a later withdrawal depends on it).
pub async fn delete_entry(pool: &PgPool, gid: i64, goal_id: i64, entry_id: i64) -> AppResult<Goal> {
    let mut tx = pool.begin().await?;
    let found: Option<i64> =
        sqlx::query_scalar("SELECT id FROM goals WHERE group_id = $1 AND id = $2 FOR UPDATE")
            .bind(gid)
            .bind(goal_id)
            .fetch_optional(&mut *tx)
            .await?;
    if found.is_none() {
        return Err(AppError::NotFound);
    }
    let res = sqlx::query("DELETE FROM goal_entries WHERE id = $2 AND goal_id = $1")
        .bind(goal_id)
        .bind(entry_id)
        .execute(&mut *tx)
        .await?;
    if res.rows_affected() == 0 {
        return Err(AppError::NotFound);
    }
    let saved: i64 = sqlx::query_scalar(
        "SELECT COALESCE(SUM(amount), 0)::BIGINT FROM goal_entries WHERE goal_id = $1",
    )
    .bind(goal_id)
    .fetch_one(&mut *tx)
    .await?;
    if saved < 0 {
        return Err(AppError::Validation(Msg::WithdrawTooMuch));
    }
    tx.commit().await?;
    get(pool, gid, goal_id).await
}

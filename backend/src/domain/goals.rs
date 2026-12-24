//! Savings goals: a target amount the group saves towards, with deposits and
//! withdrawals recorded as entries.
//!
//! Where the money is kept (`wallet_mode`):
//! - none: tracked on its own, not tied to a wallet;
//! - earmark: set aside inside an everyday wallet. Saved = sum of the entries;
//!   the wallet shows that amount as reserved and only the rest as free;
//! - dedicated: a wallet just for this goal. Saved = that wallet's balance;
//!   each deposit/withdrawal is a transfer from/to another wallet, logged as an
//!   entry linked to the transfer.

use chrono::{DateTime, NaiveDate, Utc};
use serde::{Deserialize, Serialize};
use sqlx::{FromRow, PgPool};

use super::{
    transactions::{WalletBrief, MAX_AMOUNT},
    transfers::{self, TransferInput},
    types::{GoalWalletMode, Source},
    wallets,
};
use crate::{
    crypto::Crypto,
    error::{AppError, AppResult},
    i18n::Msg,
};

pub const MAX_NAME_CHARS: usize = 60;
pub const MAX_NOTE_CHARS: usize = 200;
const MAX_ICON_BYTES: usize = 16;

#[derive(Debug, Clone, Serialize)]
pub struct Goal {
    pub id: i64,
    pub name: String,
    pub icon: String,
    pub target_amount: i64,
    pub saved_amount: i64,
    pub deadline: Option<NaiveDate>,
    pub wallet: Option<WalletBrief>,
    pub wallet_mode: Option<GoalWalletMode>,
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
    #[serde(default)]
    pub wallet_id: Option<i64>,
    #[serde(default)]
    pub wallet_mode: Option<GoalWalletMode>,
}

#[derive(Debug, Clone, Serialize, FromRow)]
pub struct GoalEntry {
    pub id: i64,
    pub amount: i64,
    pub note: String,
    /// Set for dedicated goals: the transfer that moved the money.
    pub transfer_id: Option<i64>,
    pub created_at: DateTime<Utc>,
}

/// A deposit (`amount > 0`) or withdrawal (`amount < 0`).
#[derive(Debug, Clone)]
pub struct NewEntry<'a> {
    pub amount: i64,
    pub note: &'a str,
    /// Dedicated goals: the wallet the money comes from / goes to
    /// (default: the group's main wallet). Ignored otherwise.
    pub other_wallet_id: Option<i64>,
    pub user_id: i64,
    pub source: Source,
    pub occurred_on: NaiveDate,
    /// Note of the transfer when none is given ("Nabung: Liburan").
    pub transfer_note: &'a str,
}

#[derive(FromRow)]
struct Row {
    id: i64,
    name: String,
    icon: String,
    target_amount: i64,
    entries_sum: i64,
    deadline: Option<NaiveDate>,
    wallet_id: Option<i64>,
    wallet_name: Option<String>,
    wallet_mode: Option<String>,
    created_at: DateTime<Utc>,
}

const SELECT: &str = "SELECT g.id, g.name, g.icon, g.target_amount, \
     COALESCE((SELECT SUM(e.amount) FROM goal_entries e WHERE e.goal_id = g.id), 0)::BIGINT \
       AS entries_sum, \
     g.deadline, g.wallet_id, w.name AS wallet_name, g.wallet_mode, g.created_at \
     FROM goals g LEFT JOIN wallets w ON w.id = g.wallet_id";

/// Builds the goals; dedicated ones take their wallet's balance as saved amount.
async fn finish(pool: &PgPool, gid: i64, rows: Vec<Row>) -> AppResult<Vec<Goal>> {
    let needs_balances = rows
        .iter()
        .any(|r| r.wallet_mode.as_deref() == Some("dedicated"));
    let balances = if needs_balances {
        wallets::list(pool, gid).await?
    } else {
        Vec::new()
    };
    rows.into_iter()
        .map(|r| {
            let mode = r
                .wallet_mode
                .as_deref()
                .map(str::parse::<GoalWalletMode>)
                .transpose()
                .map_err(|e| AppError::Internal(anyhow::anyhow!(e)))?;
            let saved_amount = match (mode, r.wallet_id) {
                (Some(GoalWalletMode::Dedicated), Some(wid)) => balances
                    .iter()
                    .find(|w| w.id == wid)
                    .map_or(0, |w| w.balance),
                _ => r.entries_sum,
            };
            let wallet = match (r.wallet_id, r.wallet_name) {
                (Some(id), Some(name)) => Some(WalletBrief { id, name }),
                _ => None,
            };
            Ok(Goal {
                id: r.id,
                name: r.name,
                icon: r.icon,
                target_amount: r.target_amount,
                saved_amount,
                deadline: r.deadline,
                wallet,
                wallet_mode: mode,
                created_at: r.created_at,
            })
        })
        .collect()
}

struct Clean {
    name: String,
    icon: Option<String>,
    wallet_id: Option<i64>,
    wallet_mode: Option<GoalWalletMode>,
}

async fn clean(pool: &PgPool, gid: i64, id: Option<i64>, input: &GoalInput) -> AppResult<Clean> {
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
    let (wallet_id, wallet_mode) = match (input.wallet_id, input.wallet_mode) {
        (None, None) => (None, None),
        (Some(wid), Some(mode)) => {
            let wallet = match wallets::get(pool, gid, wid).await {
                Ok(w) => w,
                Err(AppError::NotFound) => return Err(AppError::Validation(Msg::InvalidWallet)),
                Err(e) => return Err(e),
            };
            // Another goal that keeps its money in this wallet as a dedicated one.
            let owner: Option<i64> = sqlx::query_scalar(
                "SELECT id FROM goals WHERE wallet_id = $1 AND wallet_mode = 'dedicated' \
                 AND id IS DISTINCT FROM $2",
            )
            .bind(wid)
            .bind(id)
            .fetch_optional(pool)
            .await?;
            match mode {
                GoalWalletMode::Dedicated if wallet.is_default => {
                    return Err(AppError::Validation(Msg::GoalWalletDefault))
                }
                GoalWalletMode::Dedicated if owner.is_some() => {
                    return Err(AppError::Validation(Msg::GoalWalletTaken))
                }
                GoalWalletMode::Earmark if owner.is_some() => {
                    return Err(AppError::Validation(Msg::GoalWalletIsSavings))
                }
                _ => {}
            }
            (Some(wid), Some(mode))
        }
        _ => return Err(AppError::Validation(Msg::GoalWalletMode)),
    };
    Ok(Clean {
        name,
        icon,
        wallet_id,
        wallet_mode,
    })
}

fn map_unique(e: sqlx::Error) -> AppError {
    if let sqlx::Error::Database(db) = &e {
        if db.code().as_deref() == Some("23505") {
            match db.constraint() {
                Some("goals_name_uq") => return AppError::Validation(Msg::GoalNameTaken),
                Some("goals_dedicated_wallet_uq") => {
                    return AppError::Validation(Msg::GoalWalletTaken)
                }
                _ => {}
            }
        }
    }
    e.into()
}

/// Unfinished goals first (closest deadline first), then reached ones.
pub async fn list(pool: &PgPool, gid: i64) -> AppResult<Vec<Goal>> {
    let rows: Vec<Row> = sqlx::query_as(&format!(
        "{SELECT} WHERE g.group_id = $1 ORDER BY g.deadline NULLS LAST, g.created_at, g.id"
    ))
    .bind(gid)
    .fetch_all(pool)
    .await?;
    let mut goals = finish(pool, gid, rows).await?;
    goals.sort_by_key(|g| g.saved_amount >= g.target_amount);
    Ok(goals)
}

async fn one(pool: &PgPool, gid: i64, row: Option<Row>) -> AppResult<Option<Goal>> {
    match row {
        Some(r) => Ok(finish(pool, gid, vec![r]).await?.pop()),
        None => Ok(None),
    }
}

pub async fn get(pool: &PgPool, gid: i64, id: i64) -> AppResult<Goal> {
    let row: Option<Row> = sqlx::query_as(&format!("{SELECT} WHERE g.group_id = $1 AND g.id = $2"))
        .bind(gid)
        .bind(id)
        .fetch_optional(pool)
        .await?;
    one(pool, gid, row).await?.ok_or(AppError::NotFound)
}

/// Case-insensitive lookup by name (used by the bot).
pub async fn find_by_name(pool: &PgPool, gid: i64, name: &str) -> AppResult<Option<Goal>> {
    let row: Option<Row> = sqlx::query_as(&format!(
        "{SELECT} WHERE g.group_id = $1 AND lower(g.name) = lower($2)"
    ))
    .bind(gid)
    .bind(name.trim())
    .fetch_optional(pool)
    .await?;
    one(pool, gid, row).await
}

pub async fn create(pool: &PgPool, gid: i64, user_id: i64, input: GoalInput) -> AppResult<Goal> {
    let c = clean(pool, gid, None, &input).await?;
    let id: i64 = sqlx::query_scalar(
        "INSERT INTO goals (group_id, name, icon, target_amount, deadline, created_by, \
         wallet_id, wallet_mode) \
         VALUES ($1, $2, COALESCE($3, '🎯'), $4, $5, $6, $7, $8) RETURNING id",
    )
    .bind(gid)
    .bind(&c.name)
    .bind(&c.icon)
    .bind(input.target_amount)
    .bind(input.deadline)
    .bind(user_id)
    .bind(c.wallet_id)
    .bind(c.wallet_mode.map(|m| m.as_str()))
    .fetch_one(pool)
    .await
    .map_err(map_unique)?;
    get(pool, gid, id).await
}

pub async fn update(pool: &PgPool, gid: i64, id: i64, input: GoalInput) -> AppResult<Goal> {
    let c = clean(pool, gid, Some(id), &input).await?;
    let res = sqlx::query(
        "UPDATE goals SET name = $3, icon = COALESCE($4, icon), target_amount = $5, \
         deadline = $6, wallet_id = $7, wallet_mode = $8 WHERE group_id = $1 AND id = $2",
    )
    .bind(gid)
    .bind(id)
    .bind(&c.name)
    .bind(&c.icon)
    .bind(input.target_amount)
    .bind(input.deadline)
    .bind(c.wallet_id)
    .bind(c.wallet_mode.map(|m| m.as_str()))
    .execute(pool)
    .await
    .map_err(map_unique)?;
    if res.rows_affected() == 0 {
        return Err(AppError::NotFound);
    }
    get(pool, gid, id).await
}

/// Deleting a goal keeps its transfers: the money really moved.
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

fn check_entry(amount: i64, note: &str) -> AppResult<String> {
    if amount == 0 || amount.unsigned_abs() > MAX_AMOUNT.unsigned_abs() {
        return Err(AppError::Validation(Msg::EntryAmount));
    }
    let note = note.trim();
    if note.chars().count() > MAX_NOTE_CHARS {
        return Err(AppError::Validation(Msg::NoteTooLong));
    }
    Ok(note.to_string())
}

/// Adds a deposit or withdrawal. A withdrawal cannot take the saved amount
/// below zero. For a dedicated goal the money moves by transfer.
pub async fn add_entry(
    pool: &PgPool,
    crypto: &Crypto,
    gid: i64,
    goal_id: i64,
    e: NewEntry<'_>,
) -> AppResult<Goal> {
    let note = check_entry(e.amount, e.note)?;
    let goal = get(pool, gid, goal_id).await?;
    if let (Some(GoalWalletMode::Dedicated), Some(w)) = (goal.wallet_mode, &goal.wallet) {
        let savings_wallet = w.id;
        return add_dedicated(pool, crypto, gid, &goal, savings_wallet, &note, e).await;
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
    if e.amount < 0 {
        let saved: i64 = sqlx::query_scalar(
            "SELECT COALESCE(SUM(amount), 0)::BIGINT FROM goal_entries WHERE goal_id = $1",
        )
        .bind(goal_id)
        .fetch_one(&mut *tx)
        .await?;
        if saved + e.amount < 0 {
            return Err(AppError::Validation(Msg::WithdrawTooMuch));
        }
    }
    sqlx::query(
        "INSERT INTO goal_entries (goal_id, amount, note, created_by) VALUES ($1, $2, $3, $4)",
    )
    .bind(goal_id)
    .bind(e.amount)
    .bind(&note)
    .bind(e.user_id)
    .execute(&mut *tx)
    .await?;
    tx.commit().await?;
    get(pool, gid, goal_id).await
}

async fn add_dedicated(
    pool: &PgPool,
    crypto: &Crypto,
    gid: i64,
    goal: &Goal,
    savings_wallet: i64,
    note: &str,
    e: NewEntry<'_>,
) -> AppResult<Goal> {
    let other = match e.other_wallet_id {
        Some(id) => id,
        None => wallets::default_id(pool, gid).await?,
    };
    if other == savings_wallet {
        return Err(AppError::Validation(Msg::GoalSameWallet));
    }
    if e.amount < 0 && goal.saved_amount + e.amount < 0 {
        return Err(AppError::Validation(Msg::WithdrawTooMuch));
    }
    let (from, to) = if e.amount > 0 {
        (other, savings_wallet)
    } else {
        (savings_wallet, other)
    };
    let transfer_note = if note.is_empty() {
        e.transfer_note
    } else {
        note
    };
    let t = transfers::create(
        pool,
        crypto,
        gid,
        TransferInput {
            from_wallet_id: from,
            to_wallet_id: to,
            amount: e.amount.abs(),
            fee: 0,
            note: transfer_note.to_string(),
            occurred_on: e.occurred_on,
        },
        e.source,
        e.user_id,
        "",
    )
    .await?;
    sqlx::query(
        "INSERT INTO goal_entries (goal_id, amount, note, created_by, transfer_id) \
         VALUES ($1, $2, $3, $4, $5)",
    )
    .bind(goal.id)
    .bind(e.amount)
    .bind(note)
    .bind(e.user_id)
    .bind(t.id)
    .execute(pool)
    .await?;
    get(pool, gid, goal.id).await
}

/// Newest first.
pub async fn entries(pool: &PgPool, gid: i64, goal_id: i64) -> AppResult<Vec<GoalEntry>> {
    get(pool, gid, goal_id).await?;
    Ok(sqlx::query_as(
        "SELECT id, amount, note, transfer_id, created_at FROM goal_entries \
         WHERE goal_id = $1 ORDER BY created_at DESC, id DESC LIMIT 100",
    )
    .bind(goal_id)
    .fetch_all(pool)
    .await?)
}

/// Removes an entry (to fix a mistake); for a dedicated goal its transfer goes
/// too. Refused when it would leave an entry-based goal with a negative saved
/// amount (a later withdrawal depends on it).
pub async fn delete_entry(pool: &PgPool, gid: i64, goal_id: i64, entry_id: i64) -> AppResult<Goal> {
    let mut tx = pool.begin().await?;
    let mode: Option<Option<String>> = sqlx::query_scalar(
        "SELECT wallet_mode FROM goals WHERE group_id = $1 AND id = $2 FOR UPDATE",
    )
    .bind(gid)
    .bind(goal_id)
    .fetch_optional(&mut *tx)
    .await?;
    let Some(mode) = mode else {
        return Err(AppError::NotFound);
    };
    let removed: Option<Option<i64>> = sqlx::query_scalar(
        "DELETE FROM goal_entries WHERE id = $2 AND goal_id = $1 RETURNING transfer_id",
    )
    .bind(goal_id)
    .bind(entry_id)
    .fetch_optional(&mut *tx)
    .await?;
    let Some(transfer_id) = removed else {
        return Err(AppError::NotFound);
    };
    if let Some(tid) = transfer_id {
        sqlx::query("DELETE FROM transfers WHERE group_id = $1 AND id = $2")
            .bind(gid)
            .bind(tid)
            .execute(&mut *tx)
            .await?;
    }
    if mode.as_deref() != Some("dedicated") {
        let saved: i64 = sqlx::query_scalar(
            "SELECT COALESCE(SUM(amount), 0)::BIGINT FROM goal_entries WHERE goal_id = $1",
        )
        .bind(goal_id)
        .fetch_one(&mut *tx)
        .await?;
        if saved < 0 {
            return Err(AppError::Validation(Msg::WithdrawTooMuch));
        }
    }
    tx.commit().await?;
    get(pool, gid, goal_id).await
}

/// Per wallet: money set aside in it for earmarked goals, and the name of the
/// dedicated goal the wallet belongs to (if any).
pub async fn wallet_links(
    db: impl sqlx::PgExecutor<'_>,
    gid: i64,
) -> AppResult<Vec<(i64, i64, Option<String>)>> {
    Ok(sqlx::query_as(
        "SELECT g.wallet_id, \
                COALESCE(SUM(CASE WHEN g.wallet_mode = 'earmark' THEN \
                  (SELECT COALESCE(SUM(e.amount), 0) FROM goal_entries e WHERE e.goal_id = g.id) \
                  ELSE 0 END), 0)::BIGINT AS reserved, \
                MAX(CASE WHEN g.wallet_mode = 'dedicated' THEN g.name END) AS savings_goal \
         FROM goals g WHERE g.group_id = $1 AND g.wallet_id IS NOT NULL \
         GROUP BY g.wallet_id",
    )
    .bind(gid)
    .fetch_all(db)
    .await?)
}

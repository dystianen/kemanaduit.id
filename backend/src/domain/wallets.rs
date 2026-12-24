use serde::{Deserialize, Serialize};
use sqlx::{FromRow, PgConnection, PgPool};

use super::{goals, types::WalletKind};
use crate::{
    error::{AppError, AppResult},
    i18n::Msg,
    parser::WalletRef,
};

#[derive(Debug, Clone, Serialize)]
pub struct Wallet {
    pub id: i64,
    #[serde(skip)]
    pub group_id: i64,
    pub name: String,
    pub kind: WalletKind,
    pub initial_balance: i64,
    pub aliases: Vec<String>,
    pub is_default: bool,
    pub balance: i64,
    /// Set aside in this wallet for savings goals (earmarked).
    pub reserved: i64,
    /// Name of the goal this wallet is the dedicated savings wallet of.
    pub savings_goal: Option<String>,
}

impl Wallet {
    /// Money that can be spent: not set aside, not a savings wallet.
    pub fn spendable(&self) -> i64 {
        if self.savings_goal.is_some() {
            0
        } else {
            self.balance.saturating_sub(self.reserved)
        }
    }
}

#[derive(Debug, Clone, Deserialize)]
pub struct WalletInput {
    pub name: String,
    pub kind: WalletKind,
    #[serde(default)]
    pub initial_balance: i64,
    #[serde(default)]
    pub aliases: Vec<String>,
    #[serde(default)]
    pub is_default: bool,
}

#[derive(FromRow)]
struct WalletRow {
    id: i64,
    group_id: i64,
    name: String,
    kind: String,
    initial_balance: i64,
    aliases: Vec<String>,
    is_default: bool,
    balance: i64,
}

impl WalletRow {
    fn into_wallet(self) -> AppResult<Wallet> {
        Ok(Wallet {
            id: self.id,
            group_id: self.group_id,
            name: self.name,
            kind: self
                .kind
                .parse::<WalletKind>()
                .map_err(|e| AppError::Internal(anyhow::anyhow!(e)))?,
            initial_balance: self.initial_balance,
            aliases: self.aliases,
            is_default: self.is_default,
            balance: self.balance,
            reserved: 0,
            savings_goal: None,
        })
    }
}

/// Saldo = initial + Σincome − Σexpense + Σtransfer masuk − Σtransfer keluar,
/// dijumlahkan per kantong di subquery supaya baris tidak terhitung ganda.
const SELECT: &str = "SELECT w.id, w.group_id, w.name, w.kind, w.initial_balance, w.aliases, \
     w.is_default, (w.initial_balance + COALESCE(t.net, 0) + COALESCE(ti.total, 0) \
       - COALESCE(tf.total, 0))::BIGINT AS balance \
     FROM wallets w LEFT JOIN ( \
       SELECT wallet_id, SUM(CASE kind WHEN 'income' THEN amount ELSE -amount END) AS net \
       FROM transactions WHERE group_id = $1 GROUP BY wallet_id \
     ) t ON t.wallet_id = w.id \
     LEFT JOIN ( \
       SELECT to_wallet_id, SUM(amount) AS total FROM transfers \
       WHERE group_id = $1 GROUP BY to_wallet_id \
     ) ti ON ti.to_wallet_id = w.id \
     LEFT JOIN ( \
       SELECT from_wallet_id, SUM(amount) AS total FROM transfers \
       WHERE group_id = $1 GROUP BY from_wallet_id \
     ) tf ON tf.from_wallet_id = w.id";

struct Clean {
    name: String,
    aliases: Vec<String>,
}

/// Largest absolute initial balance of a wallet (Rp10 triliun).
pub const MAX_INITIAL_BALANCE: i64 = 10_000_000_000_000;
pub const MAX_NAME_CHARS: usize = 50;
pub const MAX_ALIAS_CHARS: usize = 40;

fn clean(input: &WalletInput) -> AppResult<Clean> {
    let name = input.name.trim().to_string();
    if name.is_empty() {
        return Err(AppError::Validation(Msg::WalletNameRequired));
    }
    if name.chars().count() > MAX_NAME_CHARS {
        return Err(AppError::Validation(Msg::WalletNameTooLong));
    }
    if input.initial_balance.unsigned_abs() > MAX_INITIAL_BALANCE.unsigned_abs() {
        return Err(AppError::Validation(Msg::InitialBalanceTooLarge));
    }
    let mut aliases: Vec<String> = Vec::new();
    for a in &input.aliases {
        let a = a.trim().to_lowercase();
        if a.chars().count() > MAX_ALIAS_CHARS {
            return Err(AppError::Validation(Msg::AliasTooLong));
        }
        if !a.is_empty() && !aliases.contains(&a) {
            aliases.push(a);
        }
    }
    Ok(Clean { name, aliases })
}

fn map_unique(e: sqlx::Error) -> AppError {
    if let sqlx::Error::Database(db) = &e {
        if db.code().as_deref() == Some("23505") {
            match db.constraint() {
                Some("wallets_name_uq") => return AppError::Validation(Msg::WalletNameTaken),
                Some("wallets_default_uq") => return AppError::Validation(Msg::DefaultWalletBusy),
                _ => {}
            }
        }
    }
    e.into()
}

/// Fills `reserved` / `savings_goal` from the goals kept in each wallet.
fn link(wallets: &mut [Wallet], links: Vec<(i64, i64, Option<String>)>) {
    for (wid, reserved, goal) in links {
        if let Some(w) = wallets.iter_mut().find(|w| w.id == wid) {
            w.reserved = reserved;
            w.savings_goal = goal;
        }
    }
}

pub async fn list(pool: &PgPool, gid: i64) -> AppResult<Vec<Wallet>> {
    let rows: Vec<WalletRow> = sqlx::query_as(&format!(
        "{SELECT} WHERE w.group_id = $1 ORDER BY w.is_default DESC, lower(w.name), w.id"
    ))
    .bind(gid)
    .fetch_all(pool)
    .await?;
    let mut list = rows
        .into_iter()
        .map(WalletRow::into_wallet)
        .collect::<AppResult<Vec<_>>>()?;
    link(&mut list, goals::wallet_links(pool, gid).await?);
    Ok(list)
}

pub(crate) async fn get_conn(conn: &mut PgConnection, gid: i64, id: i64) -> AppResult<Wallet> {
    let row: WalletRow = sqlx::query_as(&format!("{SELECT} WHERE w.group_id = $1 AND w.id = $2"))
        .bind(gid)
        .bind(id)
        .fetch_one(&mut *conn)
        .await?;
    let mut one = [row.into_wallet()?];
    link(&mut one, goals::wallet_links(&mut *conn, gid).await?);
    let [w] = one;
    Ok(w)
}

pub async fn get(pool: &PgPool, gid: i64, id: i64) -> AppResult<Wallet> {
    let mut conn = pool.acquire().await?;
    get_conn(&mut conn, gid, id).await
}

pub async fn create(pool: &PgPool, gid: i64, input: WalletInput) -> AppResult<Wallet> {
    let c = clean(&input)?;
    let mut tx = pool.begin().await?;
    if input.is_default {
        sqlx::query("UPDATE wallets SET is_default = false WHERE group_id = $1 AND is_default")
            .bind(gid)
            .execute(&mut *tx)
            .await?;
    }
    let id: i64 = sqlx::query_scalar(
        "INSERT INTO wallets (group_id, name, kind, initial_balance, aliases, is_default) \
         VALUES ($1, $2, $3, $4, $5, $6) RETURNING id",
    )
    .bind(gid)
    .bind(&c.name)
    .bind(input.kind.as_str())
    .bind(input.initial_balance)
    .bind(&c.aliases)
    .bind(input.is_default)
    .fetch_one(&mut *tx)
    .await
    .map_err(map_unique)?;
    let wallet = get_conn(&mut tx, gid, id).await?;
    tx.commit().await?;
    Ok(wallet)
}

pub async fn update(pool: &PgPool, gid: i64, id: i64, input: WalletInput) -> AppResult<Wallet> {
    let c = clean(&input)?;
    let mut tx = pool.begin().await?;
    let current: bool = sqlx::query_scalar(
        "SELECT is_default FROM wallets WHERE group_id = $1 AND id = $2 FOR UPDATE",
    )
    .bind(gid)
    .bind(id)
    .fetch_one(&mut *tx)
    .await?;
    // The default wallet stays default; `is_default = false` is ignored.
    let is_default = current || input.is_default;
    if is_default && !current {
        sqlx::query("UPDATE wallets SET is_default = false WHERE group_id = $1 AND is_default")
            .bind(gid)
            .execute(&mut *tx)
            .await?;
    }
    sqlx::query(
        "UPDATE wallets SET name = $3, kind = $4, initial_balance = $5, aliases = $6, \
         is_default = $7 WHERE group_id = $1 AND id = $2",
    )
    .bind(gid)
    .bind(id)
    .bind(&c.name)
    .bind(input.kind.as_str())
    .bind(input.initial_balance)
    .bind(&c.aliases)
    .bind(is_default)
    .execute(&mut *tx)
    .await
    .map_err(map_unique)?;
    let wallet = get_conn(&mut tx, gid, id).await?;
    tx.commit().await?;
    Ok(wallet)
}

pub async fn delete(pool: &PgPool, gid: i64, id: i64) -> AppResult<()> {
    let mut tx = pool.begin().await?;
    let is_default: bool = sqlx::query_scalar(
        "SELECT is_default FROM wallets WHERE group_id = $1 AND id = $2 FOR UPDATE",
    )
    .bind(gid)
    .bind(id)
    .fetch_one(&mut *tx)
    .await?;
    if is_default {
        return Err(AppError::Validation(Msg::DefaultWalletUndeletable));
    }
    let savings: Option<i64> = sqlx::query_scalar(
        "SELECT id FROM goals WHERE wallet_id = $1 AND wallet_mode = 'dedicated'",
    )
    .bind(id)
    .fetch_optional(&mut *tx)
    .await?;
    if savings.is_some() {
        return Err(AppError::Validation(Msg::WalletUsedBySavings));
    }
    // Money set aside here now counts as set aside in the default wallet.
    sqlx::query(
        "UPDATE goals SET wallet_id = \
         (SELECT id FROM wallets WHERE group_id = $1 AND is_default) \
         WHERE group_id = $1 AND wallet_id = $2",
    )
    .bind(gid)
    .bind(id)
    .execute(&mut *tx)
    .await?;
    sqlx::query(
        "UPDATE transactions SET wallet_id = \
         (SELECT id FROM wallets WHERE group_id = $1 AND is_default) \
         WHERE group_id = $1 AND wallet_id = $2",
    )
    .bind(gid)
    .bind(id)
    .execute(&mut *tx)
    .await?;
    // Transfers move to the default wallet too; ones that would then go from the
    // default wallet to itself mean nothing any more and are removed.
    sqlx::query(
        "DELETE FROM transfers WHERE group_id = $1 \
         AND ((from_wallet_id = $2 AND to_wallet_id = \
               (SELECT id FROM wallets WHERE group_id = $1 AND is_default)) \
           OR (to_wallet_id = $2 AND from_wallet_id = \
               (SELECT id FROM wallets WHERE group_id = $1 AND is_default)))",
    )
    .bind(gid)
    .bind(id)
    .execute(&mut *tx)
    .await?;
    for col in ["from_wallet_id", "to_wallet_id"] {
        sqlx::query(&format!(
            "UPDATE transfers SET {col} = \
             (SELECT id FROM wallets WHERE group_id = $1 AND is_default) \
             WHERE group_id = $1 AND {col} = $2"
        ))
        .bind(gid)
        .bind(id)
        .execute(&mut *tx)
        .await?;
    }
    sqlx::query("DELETE FROM wallets WHERE group_id = $1 AND id = $2")
        .bind(gid)
        .bind(id)
        .execute(&mut *tx)
        .await?;
    tx.commit().await?;
    Ok(())
}

pub async fn default_id(pool: &PgPool, gid: i64) -> AppResult<i64> {
    Ok(
        sqlx::query_scalar("SELECT id FROM wallets WHERE group_id = $1 AND is_default")
            .bind(gid)
            .fetch_one(pool)
            .await?,
    )
}

pub async fn refs(pool: &PgPool, gid: i64) -> AppResult<Vec<WalletRef>> {
    let rows: Vec<(i64, String, Vec<String>)> =
        sqlx::query_as("SELECT id, name, aliases FROM wallets WHERE group_id = $1 ORDER BY id")
            .bind(gid)
            .fetch_all(pool)
            .await?;
    Ok(rows
        .into_iter()
        .map(|(id, name, aliases)| WalletRef { id, name, aliases })
        .collect())
}

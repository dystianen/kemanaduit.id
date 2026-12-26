//! Money moved between two wallets of one group. A transfer is neither income
//! nor expense: it only shifts wallet balances. Its optional admin fee is a
//! normal expense transaction (`fee_tx_id`) on the source wallet, so the fee
//! counts in reports and budgets and stays editable like any other expense.

use chrono::{DateTime, NaiveDate, Utc};
use serde::{Deserialize, Serialize};
use sqlx::{FromRow, PgPool};

use super::{
    categories,
    transactions::WalletBrief,
    transactions::{
        self, check_wallet, clean_note, validate_amount, DeletedVia, NewTx, TxPatch, UserBrief,
    },
    types::{Source, TxKind},
    users::decrypt_err,
};
use crate::{
    crypto::Crypto,
    error::{AppError, AppResult},
    i18n::Msg,
    parser,
};

const DEFAULT_LIMIT: i64 = 100;
const MAX_LIMIT: i64 = 500;
/// Keyword that puts fee transactions in the Bills category (see the seed).
const FEE_KEYWORD: &str = "biaya admin";

#[derive(Debug, Clone, Serialize)]
pub struct Transfer {
    pub id: i64,
    pub from_wallet: WalletBrief,
    pub to_wallet: WalletBrief,
    pub amount: i64,
    /// Amount of the fee transaction; 0 when there is none (or it was deleted).
    pub fee: i64,
    pub fee_tx_id: Option<i64>,
    pub note: String,
    pub occurred_on: NaiveDate,
    pub source: Source,
    pub created_by: UserBrief,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct TransferInput {
    pub from_wallet_id: i64,
    pub to_wallet_id: i64,
    pub amount: i64,
    #[serde(default)]
    pub fee: i64,
    #[serde(default)]
    pub note: String,
    pub occurred_on: NaiveDate,
}

#[derive(Debug, Clone, Default, Deserialize)]
pub struct TransferFilter {
    pub from: Option<NaiveDate>,
    pub to: Option<NaiveDate>,
    pub limit: Option<i64>,
}

#[derive(FromRow)]
struct Row {
    id: i64,
    from_id: i64,
    from_name: String,
    to_id: i64,
    to_name: String,
    amount: i64,
    fee: i64,
    fee_tx_id: Option<i64>,
    note: String,
    occurred_on: NaiveDate,
    source: String,
    created_at: DateTime<Utc>,
    user_id: i64,
    user_name_enc: Vec<u8>,
}

impl Row {
    fn into_transfer(self, crypto: &Crypto) -> AppResult<Transfer> {
        Ok(Transfer {
            id: self.id,
            from_wallet: WalletBrief {
                id: self.from_id,
                name: self.from_name,
            },
            to_wallet: WalletBrief {
                id: self.to_id,
                name: self.to_name,
            },
            amount: self.amount,
            fee: self.fee,
            fee_tx_id: self.fee_tx_id,
            note: self.note,
            occurred_on: self.occurred_on,
            source: self
                .source
                .parse()
                .map_err(|e| AppError::Internal(anyhow::anyhow!("{e}")))?,
            created_by: UserBrief {
                id: self.user_id,
                display_name: crypto.decrypt(&self.user_name_enc).map_err(decrypt_err)?,
            },
            created_at: self.created_at,
        })
    }
}

const SELECT: &str = "SELECT tr.id, fw.id AS from_id, fw.name AS from_name, \
     tw.id AS to_id, tw.name AS to_name, tr.amount, COALESCE(f.amount, 0) AS fee, \
     f.id AS fee_tx_id, tr.note, tr.occurred_on, tr.source, tr.created_at, \
     u.id AS user_id, u.display_name_enc AS user_name_enc \
     FROM transfers tr \
     JOIN wallets fw ON fw.id = tr.from_wallet_id \
     JOIN wallets tw ON tw.id = tr.to_wallet_id \
     JOIN users u ON u.id = tr.created_by \
     LEFT JOIN transactions f ON f.id = tr.fee_tx_id";

struct Clean {
    note: String,
}

async fn validate(pool: &PgPool, gid: i64, input: &TransferInput) -> AppResult<Clean> {
    validate_amount(input.amount)?;
    if input.fee != 0 {
        validate_amount(input.fee)?;
    }
    if input.from_wallet_id == input.to_wallet_id {
        return Err(AppError::Validation(Msg::TransferSameWallet));
    }
    let note = clean_note(&input.note)?;
    let mut conn = pool.acquire().await?;
    check_wallet(&mut conn, gid, input.from_wallet_id).await?;
    check_wallet(&mut conn, gid, input.to_wallet_id).await?;
    Ok(Clean { note })
}

pub async fn list(
    pool: &PgPool,
    crypto: &Crypto,
    gid: i64,
    f: &TransferFilter,
) -> AppResult<Vec<Transfer>> {
    if let (Some(from), Some(to)) = (f.from, f.to) {
        if from > to {
            return Err(AppError::Validation(Msg::FromAfterTo));
        }
    }
    let limit = f.limit.unwrap_or(DEFAULT_LIMIT).clamp(1, MAX_LIMIT);
    let rows: Vec<Row> = sqlx::query_as(&format!(
        "{SELECT} WHERE tr.group_id = $1 \
         AND ($2::date IS NULL OR tr.occurred_on >= $2) \
         AND ($3::date IS NULL OR tr.occurred_on <= $3) \
         ORDER BY tr.occurred_on DESC, tr.id DESC LIMIT $4"
    ))
    .bind(gid)
    .bind(f.from)
    .bind(f.to)
    .bind(limit)
    .fetch_all(pool)
    .await?;
    rows.into_iter().map(|r| r.into_transfer(crypto)).collect()
}

pub async fn get(pool: &PgPool, crypto: &Crypto, gid: i64, id: i64) -> AppResult<Transfer> {
    let row: Row = sqlx::query_as(&format!("{SELECT} WHERE tr.group_id = $1 AND tr.id = $2"))
        .bind(gid)
        .bind(id)
        .fetch_one(pool)
        .await?;
    row.into_transfer(crypto)
}

/// Fee expense on the source wallet. `fee_note` is the localized note
/// ("Biaya admin transfer").
async fn create_fee(
    pool: &PgPool,
    crypto: &Crypto,
    gid: i64,
    input: &TransferInput,
    source: Source,
    user_id: i64,
    fee_note: &str,
) -> AppResult<i64> {
    let cats = categories::refs(pool, gid).await?;
    let tx = transactions::create(
        pool,
        crypto,
        gid,
        NewTx {
            kind: TxKind::Expense,
            amount: input.fee,
            category_id: parser::category_in(FEE_KEYWORD, &cats),
            wallet_id: Some(input.from_wallet_id),
            note: fee_note.to_string(),
            occurred_on: input.occurred_on,
            source,
            created_by: user_id,
        },
    )
    .await?;
    Ok(tx.id)
}

pub async fn create(
    pool: &PgPool,
    crypto: &Crypto,
    gid: i64,
    input: TransferInput,
    source: Source,
    user_id: i64,
    fee_note: &str,
) -> AppResult<Transfer> {
    let c = validate(pool, gid, &input).await?;
    let fee_tx_id = if input.fee > 0 {
        Some(create_fee(pool, crypto, gid, &input, source, user_id, fee_note).await?)
    } else {
        None
    };
    let res: Result<i64, sqlx::Error> = sqlx::query_scalar(
        "INSERT INTO transfers (group_id, from_wallet_id, to_wallet_id, amount, fee_tx_id, \
         note, occurred_on, source, created_by) \
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9) RETURNING id",
    )
    .bind(gid)
    .bind(input.from_wallet_id)
    .bind(input.to_wallet_id)
    .bind(input.amount)
    .bind(fee_tx_id)
    .bind(&c.note)
    .bind(input.occurred_on)
    .bind(source.as_str())
    .bind(user_id)
    .fetch_one(pool)
    .await;
    match res {
        Ok(id) => get(pool, crypto, gid, id).await,
        Err(e) => {
            // Don't leave an orphan fee behind.
            if let Some(fid) = fee_tx_id {
                let _ =
                    transactions::delete(pool, gid, fid, Some(user_id), DeletedVia::System).await;
            }
            Err(e.into())
        }
    }
}

#[allow(clippy::too_many_arguments)]
pub async fn update(
    pool: &PgPool,
    crypto: &Crypto,
    gid: i64,
    id: i64,
    input: TransferInput,
    user_id: i64,
    fee_note: &str,
) -> AppResult<Transfer> {
    let c = validate(pool, gid, &input).await?;
    let current = get(pool, crypto, gid, id).await?;
    let fee_tx_id = match (current.fee_tx_id, input.fee > 0) {
        (Some(fid), true) => {
            let patch = TxPatch {
                amount: Some(input.fee),
                wallet_id: Some(input.from_wallet_id),
                occurred_on: Some(input.occurred_on),
                ..TxPatch::default()
            };
            transactions::update(pool, crypto, gid, fid, patch, user_id).await?;
            Some(fid)
        }
        (Some(fid), false) => {
            transactions::delete(pool, gid, fid, Some(user_id), DeletedVia::System).await?;
            None
        }
        (None, true) => {
            Some(create_fee(pool, crypto, gid, &input, current.source, user_id, fee_note).await?)
        }
        (None, false) => None,
    };
    sqlx::query(
        "UPDATE transfers SET from_wallet_id = $3, to_wallet_id = $4, amount = $5, \
         fee_tx_id = $6, note = $7, occurred_on = $8 WHERE group_id = $1 AND id = $2",
    )
    .bind(gid)
    .bind(id)
    .bind(input.from_wallet_id)
    .bind(input.to_wallet_id)
    .bind(input.amount)
    .bind(fee_tx_id)
    .bind(&c.note)
    .bind(input.occurred_on)
    .execute(pool)
    .await?;
    get(pool, crypto, gid, id).await
}

/// Deletes the transfer and its fee expense.
pub async fn delete(pool: &PgPool, gid: i64, id: i64) -> AppResult<()> {
    let mut tx = pool.begin().await?;
    let fee: Option<Option<i64>> = sqlx::query_scalar(
        "DELETE FROM transfers WHERE group_id = $1 AND id = $2 RETURNING fee_tx_id",
    )
    .bind(gid)
    .bind(id)
    .fetch_optional(&mut *tx)
    .await?;
    let Some(fee) = fee else {
        return Err(AppError::NotFound);
    };
    if let Some(fid) = fee {
        sqlx::query("DELETE FROM transactions WHERE group_id = $1 AND id = $2")
            .bind(gid)
            .bind(fid)
            .execute(&mut *tx)
            .await?;
    }
    tx.commit().await?;
    Ok(())
}

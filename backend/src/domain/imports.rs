//! Importing bank statements (mutasi): rows from a CSV parsed in the browser,
//! or read from a PDF/screenshot by the AI reader, are previewed (category
//! guess, duplicate check) and then saved in one go.

use std::collections::HashMap;

use chrono::NaiveDate;
use serde::{Deserialize, Serialize};
use sqlx::PgPool;

use super::{
    categories,
    transactions::{self, check_category, check_wallet, validate_amount, NewTx},
    types::{Source, TxKind},
    wallets,
};
use crate::{
    ai::StatementRow,
    crypto::Crypto,
    error::{AppError, AppResult},
    i18n::Msg,
    parser,
};

/// Rows accepted in one preview or import.
pub const MAX_ROWS: usize = 1000;
const NOTE_MAX_CHARS: usize = 200;

/// A previewed row, ready to be ticked and imported.
#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct ImportRow {
    pub occurred_on: NaiveDate,
    pub note: String,
    pub amount: i64,
    pub kind: TxKind,
    pub category_id: Option<i64>,
    /// A transaction with the same date, kind and amount already exists
    /// (or appears earlier in the file).
    pub duplicate: bool,
}

/// A row to save.
#[derive(Debug, Clone, Deserialize)]
pub struct ImportItem {
    pub occurred_on: NaiveDate,
    pub note: String,
    pub amount: i64,
    pub kind: TxKind,
    #[serde(default)]
    pub category_id: Option<i64>,
}

/// Drops reference codes and amounts from a bank description:
/// "TRSF E-BANKING DB 2412/FTSCY/WS95051 50000.00 GOJEK" → "TRSF E-BANKING DB GOJEK".
pub fn clean_description(s: &str) -> String {
    let kept: Vec<&str> = s
        .split_whitespace()
        .filter(|w| {
            let digits = w.chars().filter(char::is_ascii_digit).count();
            !(digits >= 4 || (digits > 0 && w.contains('/')))
        })
        .collect();
    let out = if kept.is_empty() {
        s.split_whitespace().collect::<Vec<_>>().join(" ")
    } else {
        kept.join(" ")
    };
    out.chars().take(NOTE_MAX_CHARS).collect()
}

/// Turns raw signed rows into preview rows.
pub async fn prepare(
    pool: &PgPool,
    gid: i64,
    rows: Vec<StatementRow>,
) -> AppResult<Vec<ImportRow>> {
    if rows.len() > MAX_ROWS {
        return Err(AppError::Validation(Msg::ImportTooMany));
    }
    let refs = categories::refs(pool, gid).await?;
    let mut existing = existing_counts(pool, gid, &rows).await?;
    let mut out = Vec::with_capacity(rows.len());
    for r in rows {
        if r.amount == 0 || r.amount.unsigned_abs() > transactions::MAX_AMOUNT as u64 {
            continue;
        }
        let kind = if r.amount < 0 {
            TxKind::Expense
        } else {
            TxKind::Income
        };
        let amount = r.amount.abs();
        let note = clean_description(&r.description);
        let category_id = parser::category_for(&note, kind, &refs);
        let key = (r.date, kind.as_str().to_string(), amount);
        let duplicate = match existing.get_mut(&key) {
            Some(n) if *n > 0 => {
                *n -= 1;
                true
            }
            _ => false,
        };
        out.push(ImportRow {
            occurred_on: r.date,
            note,
            amount,
            kind,
            category_id,
            duplicate,
        });
    }
    Ok(out)
}

type Key = (NaiveDate, String, i64);

/// Existing transactions per (date, kind, amount) in the rows' date range.
async fn existing_counts(
    pool: &PgPool,
    gid: i64,
    rows: &[StatementRow],
) -> AppResult<HashMap<Key, i64>> {
    let (Some(from), Some(to)) = (
        rows.iter().map(|r| r.date).min(),
        rows.iter().map(|r| r.date).max(),
    ) else {
        return Ok(HashMap::new());
    };
    let found: Vec<(NaiveDate, String, i64, i64)> = sqlx::query_as(
        "SELECT occurred_on, kind, amount, count(*) FROM transactions \
         WHERE group_id = $1 AND occurred_on BETWEEN $2 AND $3 \
         GROUP BY occurred_on, kind, amount",
    )
    .bind(gid)
    .bind(from)
    .bind(to)
    .fetch_all(pool)
    .await?;
    Ok(found
        .into_iter()
        .map(|(d, k, a, n)| ((d, k, a), n))
        .collect())
}

/// Saves the rows as transactions in `wallet_id` (None = main wallet).
/// Everything is checked first, so a bad row saves nothing.
pub async fn commit(
    pool: &PgPool,
    crypto: &Crypto,
    gid: i64,
    user_id: i64,
    wallet_id: Option<i64>,
    items: Vec<ImportItem>,
) -> AppResult<usize> {
    if items.is_empty() {
        return Ok(0);
    }
    if items.len() > MAX_ROWS {
        return Err(AppError::Validation(Msg::ImportTooMany));
    }
    {
        let mut conn = pool.acquire().await?;
        if let Some(w) = wallet_id {
            check_wallet(&mut conn, gid, w).await?;
        }
        for it in &items {
            validate_amount(it.amount)?;
            if it.note.trim().chars().count() > NOTE_MAX_CHARS {
                return Err(AppError::Validation(Msg::NoteTooLong));
            }
            if let Some(c) = it.category_id {
                check_category(&mut conn, gid, c, it.kind).await?;
            }
        }
    }
    let wallet_id = match wallet_id {
        Some(w) => w,
        None => wallets::default_id(pool, gid).await?,
    };
    let mut n = 0;
    for it in items {
        transactions::create(
            pool,
            crypto,
            gid,
            NewTx {
                kind: it.kind,
                amount: it.amount,
                category_id: it.category_id,
                wallet_id: Some(wallet_id),
                note: it.note,
                occurred_on: it.occurred_on,
                source: Source::Web,
                created_by: user_id,
            },
        )
        .await?;
        n += 1;
    }
    Ok(n)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cleans_bank_descriptions() {
        assert_eq!(
            clean_description("TRSF E-BANKING DB 2412/FTSCY/WS95051 50000.00 GOJEK"),
            "TRSF E-BANKING DB GOJEK"
        );
        assert_eq!(
            clean_description("  QRIS   Kopi  Kenangan "),
            "QRIS Kopi Kenangan"
        );
        assert_eq!(clean_description("123456 7890"), "123456 7890");
    }
}

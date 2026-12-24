//! Receipt-scan quota and turning a [`ReceiptDraft`] into a transaction draft.

use chrono::{DateTime, Duration, NaiveDate, Utc};
use serde::Serialize;
use sqlx::PgPool;

use super::{categories::Category, types::TxKind};
use crate::{
    ai::ReceiptDraft,
    error::AppResult,
    parser::{category_in, CategoryRef},
};

/// Scans per user per rolling 24 hours (protects the free AI quota).
pub const DAILY_LIMIT: i64 = 30;
/// Receipt dates older than this (or in the future) fall back to today.
const MAX_AGE_DAYS: i64 = 62;

/// Counts a scan against the quota; `false` when the limit is reached.
pub async fn take_quota(pool: &PgPool, user_id: i64, now: DateTime<Utc>) -> AppResult<bool> {
    let used: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM receipt_scans WHERE user_id = $1 AND created_at > $2",
    )
    .bind(user_id)
    .bind(now - Duration::hours(24))
    .fetch_one(pool)
    .await?;
    if used >= DAILY_LIMIT {
        return Ok(false);
    }
    sqlx::query("INSERT INTO receipt_scans (user_id, created_at) VALUES ($1, $2)")
        .bind(user_id)
        .bind(now)
        .execute(pool)
        .await?;
    Ok(true)
}

/// Expense prefilled from a receipt.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct TxDraft {
    pub amount: i64,
    pub note: String,
    pub occurred_on: NaiveDate,
    pub category_id: Option<i64>,
}

/// Picks the category (the model's choice, else a keyword in the merchant
/// name), the date (receipt date when plausible, else `today`) and the note.
/// `None` when no total was read.
pub fn to_tx_draft(
    d: &ReceiptDraft,
    cats: &[Category],
    refs: &[CategoryRef],
    today: NaiveDate,
    fallback_note: &str,
) -> Option<TxDraft> {
    let amount = d.total.filter(|_| d.is_receipt)?;
    let by_name = d.category.as_deref().and_then(|name| {
        cats.iter()
            .find(|c| c.kind == TxKind::Expense && c.name.eq_ignore_ascii_case(name))
            .map(|c| c.id)
    });
    let by_keyword = || d.merchant.as_deref().and_then(|m| category_in(m, refs));
    let occurred_on = d
        .date
        .filter(|x| *x <= today && *x >= today - Duration::days(MAX_AGE_DAYS))
        .unwrap_or(today);
    Some(TxDraft {
        amount,
        note: d
            .merchant
            .clone()
            .unwrap_or_else(|| fallback_note.to_string()),
        occurred_on,
        category_id: by_name.or_else(by_keyword),
    })
}

/// Note used when the merchant name could not be read.
pub fn fallback_note(lang: crate::i18n::Lang) -> &'static str {
    match lang {
        crate::i18n::Lang::Id => "Belanja (struk)",
        crate::i18n::Lang::En => "Receipt",
    }
}

/// Expense category names offered to the model.
pub fn expense_names(cats: &[Category]) -> Vec<String> {
    cats.iter()
        .filter(|c| c.kind == TxKind::Expense)
        .map(|c| c.name.clone())
        .collect()
}

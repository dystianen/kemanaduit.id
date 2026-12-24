//! Debts and receivables (hutang-piutang): money lent to or borrowed from a
//! person, paid back in one or more payments. Tracked separately from wallets.

use chrono::{DateTime, NaiveDate, Utc};
use serde::{Deserialize, Serialize};
use sqlx::{FromRow, PgPool};

use super::{transactions::MAX_AMOUNT, types::DebtDirection};
use crate::{
    error::{AppError, AppResult},
    i18n::Msg,
};

pub const MAX_PERSON_CHARS: usize = 60;
pub const MAX_NOTE_CHARS: usize = 200;

#[derive(Debug, Clone, Serialize)]
pub struct Debt {
    pub id: i64,
    pub direction: DebtDirection,
    pub person: String,
    pub amount: i64,
    pub paid_amount: i64,
    pub remaining: i64,
    pub settled: bool,
    pub note: String,
    pub due_on: Option<NaiveDate>,
    pub created_at: DateTime<Utc>,
    pub payments: Vec<Payment>,
}

#[derive(Debug, Clone, Serialize, FromRow)]
pub struct Payment {
    pub id: i64,
    pub amount: i64,
    pub paid_on: NaiveDate,
}

#[derive(Debug, Clone, Deserialize)]
pub struct DebtInput {
    pub direction: DebtDirection,
    pub person: String,
    pub amount: i64,
    #[serde(default)]
    pub note: String,
    #[serde(default)]
    pub due_on: Option<NaiveDate>,
}

/// Open totals of a group.
#[derive(Debug, Clone, Copy, Default, Serialize, PartialEq, Eq)]
pub struct DebtTotals {
    /// Still owed to the group (piutang).
    pub owed_to_you: i64,
    /// Still owed by the group (hutang).
    pub you_owe: i64,
}

#[derive(FromRow)]
struct DebtRow {
    id: i64,
    direction: String,
    person: String,
    amount: i64,
    paid_amount: i64,
    note: String,
    due_on: Option<NaiveDate>,
    created_at: DateTime<Utc>,
}

const SELECT: &str = "SELECT d.id, d.direction, d.person, d.amount, \
     COALESCE((SELECT SUM(p.amount) FROM debt_payments p WHERE p.debt_id = d.id), 0)::BIGINT \
       AS paid_amount, \
     d.note, d.due_on, d.created_at FROM debts d";

impl DebtRow {
    fn into_debt(self, payments: Vec<Payment>) -> AppResult<Debt> {
        let remaining = (self.amount - self.paid_amount).max(0);
        Ok(Debt {
            id: self.id,
            direction: self
                .direction
                .parse()
                .map_err(|e| AppError::Internal(anyhow::anyhow!("{e}")))?,
            person: self.person,
            amount: self.amount,
            paid_amount: self.paid_amount,
            remaining,
            settled: remaining == 0,
            note: self.note,
            due_on: self.due_on,
            created_at: self.created_at,
            payments,
        })
    }
}

fn validate(input: &DebtInput) -> AppResult<(String, String)> {
    let person = input.person.trim().to_string();
    let len = person.chars().count();
    if len == 0 || len > MAX_PERSON_CHARS {
        return Err(AppError::Validation(Msg::PersonLength));
    }
    if input.amount <= 0 || input.amount > MAX_AMOUNT {
        return Err(AppError::Validation(Msg::DebtAmount));
    }
    let note = input.note.trim().to_string();
    if note.chars().count() > MAX_NOTE_CHARS {
        return Err(AppError::Validation(Msg::NoteTooLong));
    }
    Ok((person, note))
}

async fn with_payments(pool: &PgPool, rows: Vec<DebtRow>) -> AppResult<Vec<Debt>> {
    let ids: Vec<i64> = rows.iter().map(|r| r.id).collect();
    let all: Vec<(i64, i64, i64, NaiveDate)> = sqlx::query_as(
        "SELECT debt_id, id, amount, paid_on FROM debt_payments \
         WHERE debt_id = ANY($1) ORDER BY paid_on, id",
    )
    .bind(&ids)
    .fetch_all(pool)
    .await?;
    rows.into_iter()
        .map(|r| {
            let payments = all
                .iter()
                .filter(|p| p.0 == r.id)
                .map(|p| Payment {
                    id: p.1,
                    amount: p.2,
                    paid_on: p.3,
                })
                .collect();
            r.into_debt(payments)
        })
        .collect()
}

/// Open debts first (earliest due date first), then settled ones (newest first).
pub async fn list(pool: &PgPool, gid: i64) -> AppResult<Vec<Debt>> {
    let rows: Vec<DebtRow> = sqlx::query_as(&format!(
        "{SELECT} WHERE d.group_id = $1 ORDER BY d.due_on NULLS LAST, d.created_at, d.id"
    ))
    .bind(gid)
    .fetch_all(pool)
    .await?;
    let debts = with_payments(pool, rows).await?;
    let (open, mut settled): (Vec<_>, Vec<_>) = debts.into_iter().partition(|d| !d.settled);
    settled.sort_by_key(|d| std::cmp::Reverse(d.created_at));
    Ok(open.into_iter().chain(settled).collect())
}

pub async fn get(pool: &PgPool, gid: i64, id: i64) -> AppResult<Debt> {
    let row: DebtRow = sqlx::query_as(&format!("{SELECT} WHERE d.group_id = $1 AND d.id = $2"))
        .bind(gid)
        .bind(id)
        .fetch_one(pool)
        .await?;
    with_payments(pool, vec![row])
        .await?
        .pop()
        .ok_or(AppError::NotFound)
}

pub async fn totals(pool: &PgPool, gid: i64) -> AppResult<DebtTotals> {
    let (owed_to_you, you_owe): (i64, i64) = sqlx::query_as(
        "SELECT COALESCE(SUM(r) FILTER (WHERE direction = 'lent'), 0)::BIGINT, \
                COALESCE(SUM(r) FILTER (WHERE direction = 'borrowed'), 0)::BIGINT \
         FROM (SELECT d.direction, GREATEST(d.amount - COALESCE( \
                 (SELECT SUM(p.amount) FROM debt_payments p WHERE p.debt_id = d.id), 0), 0) AS r \
               FROM debts d WHERE d.group_id = $1) x",
    )
    .bind(gid)
    .fetch_one(pool)
    .await?;
    Ok(DebtTotals {
        owed_to_you,
        you_owe,
    })
}

pub async fn create(pool: &PgPool, gid: i64, user_id: i64, input: DebtInput) -> AppResult<Debt> {
    let (person, note) = validate(&input)?;
    let id: i64 = sqlx::query_scalar(
        "INSERT INTO debts (group_id, direction, person, amount, note, due_on, created_by) \
         VALUES ($1, $2, $3, $4, $5, $6, $7) RETURNING id",
    )
    .bind(gid)
    .bind(input.direction.as_str())
    .bind(&person)
    .bind(input.amount)
    .bind(&note)
    .bind(input.due_on)
    .bind(user_id)
    .fetch_one(pool)
    .await?;
    get(pool, gid, id).await
}

/// Full update. The amount cannot drop below what was already paid.
pub async fn update(pool: &PgPool, gid: i64, id: i64, input: DebtInput) -> AppResult<Debt> {
    let (person, note) = validate(&input)?;
    let current = get(pool, gid, id).await?;
    if input.amount < current.paid_amount {
        return Err(AppError::Validation(Msg::PaymentTooMuch));
    }
    sqlx::query(
        "UPDATE debts SET direction = $3, person = $4, amount = $5, note = $6, due_on = $7 \
         WHERE group_id = $1 AND id = $2",
    )
    .bind(gid)
    .bind(id)
    .bind(input.direction.as_str())
    .bind(&person)
    .bind(input.amount)
    .bind(&note)
    .bind(input.due_on)
    .execute(pool)
    .await?;
    get(pool, gid, id).await
}

pub async fn delete(pool: &PgPool, gid: i64, id: i64) -> AppResult<()> {
    let res = sqlx::query("DELETE FROM debts WHERE group_id = $1 AND id = $2")
        .bind(gid)
        .bind(id)
        .execute(pool)
        .await?;
    if res.rows_affected() == 0 {
        return Err(AppError::NotFound);
    }
    Ok(())
}

/// Records a payment; `None` pays off whatever is left.
pub async fn pay(
    pool: &PgPool,
    gid: i64,
    id: i64,
    user_id: i64,
    amount: Option<i64>,
    paid_on: NaiveDate,
) -> AppResult<Debt> {
    let mut tx = pool.begin().await?;
    let row: Option<(i64, i64)> = sqlx::query_as(
        "SELECT d.amount, COALESCE((SELECT SUM(p.amount) FROM debt_payments p \
           WHERE p.debt_id = d.id), 0)::BIGINT \
         FROM debts d WHERE d.group_id = $1 AND d.id = $2 FOR UPDATE",
    )
    .bind(gid)
    .bind(id)
    .fetch_optional(&mut *tx)
    .await?;
    let Some((total, paid)) = row else {
        return Err(AppError::NotFound);
    };
    let remaining = total - paid;
    let amount = amount.unwrap_or(remaining);
    if remaining <= 0 || amount > remaining {
        return Err(AppError::Validation(Msg::PaymentTooMuch));
    }
    if amount <= 0 {
        return Err(AppError::Validation(Msg::DebtAmount));
    }
    sqlx::query(
        "INSERT INTO debt_payments (debt_id, amount, paid_on, created_by) VALUES ($1, $2, $3, $4)",
    )
    .bind(id)
    .bind(amount)
    .bind(paid_on)
    .bind(user_id)
    .execute(&mut *tx)
    .await?;
    tx.commit().await?;
    get(pool, gid, id).await
}

pub async fn delete_payment(pool: &PgPool, gid: i64, id: i64, payment_id: i64) -> AppResult<Debt> {
    let res = sqlx::query(
        "DELETE FROM debt_payments p USING debts d \
         WHERE p.id = $3 AND p.debt_id = d.id AND d.id = $2 AND d.group_id = $1",
    )
    .bind(gid)
    .bind(id)
    .bind(payment_id)
    .execute(pool)
    .await?;
    if res.rows_affected() == 0 {
        return Err(AppError::NotFound);
    }
    get(pool, gid, id).await
}

/// Open debts with `person` (case-insensitive), oldest first. Used by the bot.
pub async fn open_with(pool: &PgPool, gid: i64, person: &str) -> AppResult<Vec<Debt>> {
    let rows: Vec<DebtRow> = sqlx::query_as(&format!(
        "{SELECT} WHERE d.group_id = $1 AND lower(d.person) = lower($2) \
         ORDER BY d.created_at, d.id"
    ))
    .bind(gid)
    .bind(person.trim())
    .fetch_all(pool)
    .await?;
    Ok(with_payments(pool, rows)
        .await?
        .into_iter()
        .filter(|d| !d.settled)
        .collect())
}

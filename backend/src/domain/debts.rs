//! Debts and receivables (hutang-piutang): money lent to or borrowed from a
//! person, paid back in one or more payments (cicilan). Making the debt and each payment
//! can also move money in a wallet: that is recorded as a normal transaction linked here.

use chrono::{DateTime, NaiveDate, Utc};
use serde::{Deserialize, Serialize};
use sqlx::{FromRow, PgPool};

use super::{
    transactions::{self, DeletedVia, NewTx, WalletBrief, MAX_AMOUNT},
    types::{DebtDirection, Source, TxKind},
};
use crate::{
    crypto::Crypto,
    error::{AppError, AppResult},
    i18n::{debts as notes, Lang, Msg},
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
    /// Wallet the money came from / went to when the debt was made.
    pub wallet: Option<WalletBrief>,
    pub payments: Vec<Payment>,
}

#[derive(Debug, Clone, Serialize)]
pub struct Payment {
    pub id: i64,
    pub amount: i64,
    pub paid_on: NaiveDate,
    /// Wallet the payment was recorded in; `None` = not recorded in a wallet.
    pub wallet: Option<WalletBrief>,
}

/// A payment to record. `amount: None` pays off whatever is left; `wallet_id: None` keeps the
/// payment out of the wallets.
#[derive(Debug, Clone)]
pub struct PayInput {
    pub amount: Option<i64>,
    /// `None`: today.
    pub paid_on: Option<NaiveDate>,
    pub wallet_id: Option<i64>,
}

/// Who records a debt or payment, and from where; used for the wallet transactions.
#[derive(Debug, Clone, Copy)]
pub struct Actor {
    pub user_id: i64,
    pub lang: Lang,
    pub source: Source,
    /// Today in the user's timezone.
    pub today: NaiveDate,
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
    /// Only on create: also record the money handed over in this wallet.
    #[serde(default)]
    pub wallet_id: Option<i64>,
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
    wallet_id: Option<i64>,
    wallet_name: Option<String>,
}

const SELECT: &str = "SELECT d.id, d.direction, d.person, d.amount, \
     COALESCE((SELECT SUM(p.amount) FROM debt_payments p WHERE p.debt_id = d.id), 0)::BIGINT \
       AS paid_amount, \
     d.note, d.due_on, d.created_at, w.id AS wallet_id, w.name AS wallet_name \
     FROM debts d \
     LEFT JOIN transactions t ON t.id = d.transaction_id \
     LEFT JOIN wallets w ON w.id = t.wallet_id";

fn wallet_brief(id: Option<i64>, name: Option<String>) -> Option<WalletBrief> {
    Some(WalletBrief {
        id: id?,
        name: name?,
    })
}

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
            wallet: wallet_brief(self.wallet_id, self.wallet_name),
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
    #[allow(clippy::type_complexity)]
    let all: Vec<(i64, i64, i64, NaiveDate, Option<i64>, Option<String>)> = sqlx::query_as(
        "SELECT p.debt_id, p.id, p.amount, p.paid_on, w.id, w.name FROM debt_payments p \
         LEFT JOIN transactions t ON t.id = p.transaction_id \
         LEFT JOIN wallets w ON w.id = t.wallet_id \
         WHERE p.debt_id = ANY($1) ORDER BY p.paid_on, p.id",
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
                    wallet: wallet_brief(p.4, p.5.clone()),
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

/// Kind of the transaction that moves the money when the debt is made.
fn opening_kind(dir: DebtDirection) -> TxKind {
    match dir {
        DebtDirection::Lent => TxKind::Expense,
        DebtDirection::Borrowed => TxKind::Income,
    }
}

/// Kind of the transaction a payment on the debt creates.
fn payment_kind(dir: DebtDirection) -> TxKind {
    match dir {
        DebtDirection::Lent => TxKind::Income,
        DebtDirection::Borrowed => TxKind::Expense,
    }
}

/// Records the debt; with `wallet_id` the money handed over is recorded in that wallet too
/// (lent: an expense, borrowed: an income).
pub async fn create(
    pool: &PgPool,
    crypto: &Crypto,
    gid: i64,
    actor: &Actor,
    input: DebtInput,
) -> AppResult<Debt> {
    let (person, note) = validate(&input)?;
    let tx_id = match input.wallet_id {
        Some(w) => Some(
            transactions::create(
                pool,
                crypto,
                gid,
                NewTx {
                    kind: opening_kind(input.direction),
                    amount: input.amount,
                    category_id: None,
                    wallet_id: Some(w),
                    note: notes::opening_note(actor.lang, input.direction, &person),
                    occurred_on: actor.today,
                    source: actor.source,
                    created_by: actor.user_id,
                },
            )
            .await?
            .id,
        ),
        None => None,
    };
    let id: i64 = sqlx::query_scalar(
        "INSERT INTO debts (group_id, direction, person, amount, note, due_on, created_by, \
         transaction_id) VALUES ($1, $2, $3, $4, $5, $6, $7, $8) RETURNING id",
    )
    .bind(gid)
    .bind(input.direction.as_str())
    .bind(&person)
    .bind(input.amount)
    .bind(&note)
    .bind(input.due_on)
    .bind(actor.user_id)
    .bind(tx_id)
    .fetch_one(pool)
    .await?;
    get(pool, gid, id).await
}

/// Full update. The amount cannot drop below what was already paid. A linked opening
/// transaction follows the new amount and direction. `wallet_id` is ignored here.
pub async fn update(pool: &PgPool, gid: i64, id: i64, input: DebtInput) -> AppResult<Debt> {
    let (person, note) = validate(&input)?;
    let current = get(pool, gid, id).await?;
    if input.amount < current.paid_amount {
        return Err(AppError::Validation(Msg::PaymentTooMuch));
    }
    let mut tx = pool.begin().await?;
    let tx_id: Option<i64> = sqlx::query_scalar(
        "UPDATE debts SET direction = $3, person = $4, amount = $5, note = $6, due_on = $7 \
         WHERE group_id = $1 AND id = $2 RETURNING transaction_id",
    )
    .bind(gid)
    .bind(id)
    .bind(input.direction.as_str())
    .bind(&person)
    .bind(input.amount)
    .bind(&note)
    .bind(input.due_on)
    .fetch_one(&mut *tx)
    .await?;
    if let Some(t) = tx_id {
        // A category of the old kind would no longer fit, so it is cleared on a flip.
        sqlx::query(
            "UPDATE transactions SET amount = $3, \
               category_id = CASE WHEN kind = $4 THEN category_id END, kind = $4, \
               updated_at = now() \
             WHERE group_id = $1 AND id = $2",
        )
        .bind(gid)
        .bind(t)
        .bind(input.amount)
        .bind(opening_kind(input.direction).as_str())
        .execute(&mut *tx)
        .await?;
    }
    tx.commit().await?;
    get(pool, gid, id).await
}

/// Deletes the debt with its payments and the wallet transactions they created (those are
/// archived like any deleted transaction, so they can still be restored for 30 days).
pub async fn delete(
    pool: &PgPool,
    gid: i64,
    id: i64,
    actor: i64,
    via: DeletedVia,
) -> AppResult<()> {
    let linked: Vec<i64> = sqlx::query_scalar(
        "SELECT d.transaction_id FROM debts d \
         WHERE d.group_id = $1 AND d.id = $2 AND d.transaction_id IS NOT NULL \
         UNION ALL \
         SELECT p.transaction_id FROM debt_payments p JOIN debts d ON d.id = p.debt_id \
         WHERE d.group_id = $1 AND d.id = $2 AND p.transaction_id IS NOT NULL",
    )
    .bind(gid)
    .bind(id)
    .fetch_all(pool)
    .await?;
    let res = sqlx::query("DELETE FROM debts WHERE group_id = $1 AND id = $2")
        .bind(gid)
        .bind(id)
        .execute(pool)
        .await?;
    if res.rows_affected() == 0 {
        return Err(AppError::NotFound);
    }
    for t in linked {
        delete_linked(pool, gid, t, actor, via).await?;
    }
    Ok(())
}

/// A linked transaction may already be gone; that is fine.
async fn delete_linked(
    pool: &PgPool,
    gid: i64,
    tx_id: i64,
    actor: i64,
    via: DeletedVia,
) -> AppResult<()> {
    match transactions::delete(pool, gid, tx_id, Some(actor), via).await {
        Ok(()) | Err(AppError::NotFound) => Ok(()),
        Err(e) => Err(e),
    }
}

/// Records a payment (cicilan). With a wallet it is also recorded there: money coming back
/// on a receivable is an income, paying off a debt is an expense.
pub async fn pay(
    pool: &PgPool,
    crypto: &Crypto,
    gid: i64,
    id: i64,
    actor: &Actor,
    input: PayInput,
) -> AppResult<Debt> {
    let paid_on = input.paid_on.unwrap_or(actor.today);
    let mut tx = pool.begin().await?;
    let row: Option<(i64, i64, String, String)> = sqlx::query_as(
        "SELECT d.amount, COALESCE((SELECT SUM(p.amount) FROM debt_payments p \
           WHERE p.debt_id = d.id), 0)::BIGINT, d.direction, d.person \
         FROM debts d WHERE d.group_id = $1 AND d.id = $2 FOR UPDATE",
    )
    .bind(gid)
    .bind(id)
    .fetch_optional(&mut *tx)
    .await?;
    let Some((total, paid, direction, person)) = row else {
        return Err(AppError::NotFound);
    };
    let direction: DebtDirection = direction
        .parse()
        .map_err(|e| AppError::Internal(anyhow::anyhow!("{e}")))?;
    let remaining = total - paid;
    let amount = input.amount.unwrap_or(remaining);
    if remaining <= 0 || amount > remaining {
        return Err(AppError::Validation(Msg::PaymentTooMuch));
    }
    if amount <= 0 {
        return Err(AppError::Validation(Msg::DebtAmount));
    }
    let payment_id: i64 = sqlx::query_scalar(
        "INSERT INTO debt_payments (debt_id, amount, paid_on, created_by) \
         VALUES ($1, $2, $3, $4) RETURNING id",
    )
    .bind(id)
    .bind(amount)
    .bind(paid_on)
    .bind(actor.user_id)
    .fetch_one(&mut *tx)
    .await?;
    tx.commit().await?;

    if let Some(w) = input.wallet_id {
        let created = transactions::create(
            pool,
            crypto,
            gid,
            NewTx {
                kind: payment_kind(direction),
                amount,
                category_id: None,
                wallet_id: Some(w),
                note: notes::payment_note(actor.lang, direction, &person),
                occurred_on: paid_on,
                source: actor.source,
                created_by: actor.user_id,
            },
        )
        .await;
        let created = match created {
            Ok(t) => t,
            Err(e) => {
                // Keep the payment and the wallet in step: no transaction, no payment.
                sqlx::query("DELETE FROM debt_payments WHERE id = $1")
                    .bind(payment_id)
                    .execute(pool)
                    .await?;
                return Err(e);
            }
        };
        sqlx::query("UPDATE debt_payments SET transaction_id = $2 WHERE id = $1")
            .bind(payment_id)
            .bind(created.id)
            .execute(pool)
            .await?;
    }
    get(pool, gid, id).await
}

/// Removes a payment and the wallet transaction it created.
pub async fn delete_payment(
    pool: &PgPool,
    gid: i64,
    id: i64,
    payment_id: i64,
    actor: i64,
    via: DeletedVia,
) -> AppResult<Debt> {
    let removed: Option<Option<i64>> = sqlx::query_scalar(
        "DELETE FROM debt_payments p USING debts d \
         WHERE p.id = $3 AND p.debt_id = d.id AND d.id = $2 AND d.group_id = $1 \
         RETURNING p.transaction_id",
    )
    .bind(gid)
    .bind(id)
    .bind(payment_id)
    .fetch_optional(pool)
    .await?;
    let Some(linked) = removed else {
        return Err(AppError::NotFound);
    };
    if let Some(t) = linked {
        delete_linked(pool, gid, t, actor, via).await?;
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

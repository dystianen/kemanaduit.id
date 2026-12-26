use chrono::{DateTime, NaiveDate, Utc};
use serde::{Deserialize, Deserializer, Serialize};
use sqlx::{FromRow, PgConnection, PgPool, Postgres, QueryBuilder};

use super::{
    categories,
    types::{Source, TxKind},
    users::decrypt_err,
    wallets,
};
use crate::{
    crypto::Crypto,
    error::{AppError, AppResult},
    i18n::Msg,
    util::new_short_id,
};

const DEFAULT_LIMIT: i64 = 50;
const MAX_LIMIT: i64 = 200;
const SHORT_ID_ATTEMPTS: usize = 5;
const NOTE_MAX_CHARS: usize = 200;

#[derive(Debug, Clone, Serialize)]
pub struct CategoryBrief {
    pub id: i64,
    pub name: String,
    pub icon: String,
    pub color: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct WalletBrief {
    pub id: i64,
    pub name: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct UserBrief {
    pub id: i64,
    pub display_name: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct TxView {
    pub id: i64,
    pub short_id: String,
    pub kind: TxKind,
    pub amount: i64,
    pub note: String,
    pub occurred_on: NaiveDate,
    pub source: Source,
    pub category: Option<CategoryBrief>,
    pub wallet: WalletBrief,
    pub created_by: UserBrief,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Clone)]
pub struct NewTx {
    pub kind: TxKind,
    pub amount: i64,
    pub category_id: Option<i64>,
    pub wallet_id: Option<i64>,
    pub note: String,
    pub occurred_on: NaiveDate,
    pub source: Source,
    pub created_by: i64,
}

#[derive(Debug, Clone, Default, Deserialize)]
pub struct TxFilter {
    pub kind: Option<TxKind>,
    pub category_id: Option<i64>,
    pub wallet_id: Option<i64>,
    pub created_by: Option<i64>,
    pub from: Option<NaiveDate>,
    pub to: Option<NaiveDate>,
    pub q: Option<String>,
    pub cursor: Option<String>,
    pub limit: Option<i64>,
}

#[derive(Debug, Clone, Serialize)]
pub struct TxPage {
    pub items: Vec<TxView>,
    pub next_cursor: Option<String>,
}

/// `category_id`: absent = unchanged, `null` = clear, number = set.
#[derive(Debug, Clone, Default, Deserialize)]
pub struct TxPatch {
    pub kind: Option<TxKind>,
    pub amount: Option<i64>,
    #[serde(default, deserialize_with = "double_option")]
    pub category_id: Option<Option<i64>>,
    pub wallet_id: Option<i64>,
    pub note: Option<String>,
    pub occurred_on: Option<NaiveDate>,
}

fn double_option<'de, D, T>(d: D) -> Result<Option<Option<T>>, D::Error>
where
    D: Deserializer<'de>,
    T: Deserialize<'de>,
{
    Option::<T>::deserialize(d).map(Some)
}

#[derive(FromRow)]
struct TxRow {
    id: i64,
    short_id: String,
    kind: String,
    amount: i64,
    note: String,
    occurred_on: NaiveDate,
    source: String,
    created_at: DateTime<Utc>,
    cat_id: Option<i64>,
    cat_name: Option<String>,
    cat_icon: Option<String>,
    cat_color: Option<String>,
    wallet_id: i64,
    wallet_name: String,
    user_id: i64,
    user_name_enc: Vec<u8>,
}

impl TxRow {
    fn into_view(self, crypto: &Crypto) -> AppResult<TxView> {
        let internal =
            |e: crate::domain::types::ParseEnumError| AppError::Internal(anyhow::anyhow!(e));
        let category = match (self.cat_id, self.cat_name, self.cat_icon, self.cat_color) {
            (Some(id), Some(name), Some(icon), Some(color)) => Some(CategoryBrief {
                id,
                name,
                icon,
                color,
            }),
            _ => None,
        };
        Ok(TxView {
            id: self.id,
            short_id: self.short_id,
            kind: self.kind.parse().map_err(internal)?,
            amount: self.amount,
            note: self.note,
            occurred_on: self.occurred_on,
            source: self.source.parse().map_err(internal)?,
            category,
            wallet: WalletBrief {
                id: self.wallet_id,
                name: self.wallet_name,
            },
            created_by: UserBrief {
                id: self.user_id,
                display_name: crypto.decrypt(&self.user_name_enc).map_err(decrypt_err)?,
            },
            created_at: self.created_at,
        })
    }
}

/// One query joins everything the view needs (no N+1).
const SELECT: &str = "SELECT t.id, t.short_id, t.kind, t.amount, t.note, t.occurred_on, \
     t.source, t.created_at, c.id AS cat_id, c.name AS cat_name, c.icon AS cat_icon, \
     c.color AS cat_color, w.id AS wallet_id, w.name AS wallet_name, \
     u.id AS user_id, u.display_name_enc AS user_name_enc \
     FROM transactions t \
     LEFT JOIN categories c ON c.id = t.category_id \
     JOIN wallets w ON w.id = t.wallet_id \
     JOIN users u ON u.id = t.created_by";

/// Largest amount of a single transaction (Rp1 triliun).
pub const MAX_AMOUNT: i64 = 1_000_000_000_000;

pub(crate) fn validate_amount(amount: i64) -> AppResult<()> {
    if amount <= 0 {
        return Err(AppError::Validation(Msg::AmountNotPositive));
    }
    if amount > MAX_AMOUNT {
        return Err(AppError::Validation(Msg::AmountTooLarge));
    }
    Ok(())
}

pub(crate) fn clean_note(note: &str) -> AppResult<String> {
    let note = note.trim();
    if note.chars().count() > NOTE_MAX_CHARS {
        return Err(AppError::Validation(Msg::NoteTooLong));
    }
    Ok(note.to_string())
}

/// The category must exist in the group and match `kind`.
pub(crate) async fn check_category(
    conn: &mut PgConnection,
    gid: i64,
    id: i64,
    kind: TxKind,
) -> AppResult<()> {
    match categories::get_conn(conn, gid, id).await {
        Ok(c) if c.kind == kind => Ok(()),
        Ok(_) | Err(AppError::NotFound) => Err(AppError::Validation(Msg::InvalidCategory)),
        Err(e) => Err(e),
    }
}

pub(crate) async fn check_wallet(conn: &mut PgConnection, gid: i64, id: i64) -> AppResult<()> {
    match wallets::get_conn(conn, gid, id).await {
        Ok(_) => Ok(()),
        Err(AppError::NotFound) => Err(AppError::Validation(Msg::InvalidWallet)),
        Err(e) => Err(e),
    }
}

fn is_short_id_collision(e: &sqlx::Error) -> bool {
    matches!(e, sqlx::Error::Database(db)
        if db.code().as_deref() == Some("23505")
            && db.constraint() == Some("transactions_group_id_short_id_key"))
}

/// The original chat message is never stored (`raw_text` stays NULL).
pub async fn create(pool: &PgPool, crypto: &Crypto, gid: i64, new: NewTx) -> AppResult<TxView> {
    validate_amount(new.amount)?;
    let note = clean_note(&new.note)?;
    {
        let mut conn = pool.acquire().await?;
        if let Some(cid) = new.category_id {
            check_category(&mut conn, gid, cid, new.kind).await?;
        }
        if let Some(id) = new.wallet_id {
            check_wallet(&mut conn, gid, id).await?;
        }
    }
    let wallet_id = match new.wallet_id {
        Some(id) => id,
        None => wallets::default_id(pool, gid).await?,
    };
    for _ in 0..SHORT_ID_ATTEMPTS {
        let res: Result<i64, sqlx::Error> = sqlx::query_scalar(
            "INSERT INTO transactions (short_id, group_id, kind, amount, category_id, wallet_id, \
             note, occurred_on, source, created_by) \
             VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10) RETURNING id",
        )
        .bind(new_short_id())
        .bind(gid)
        .bind(new.kind.as_str())
        .bind(new.amount)
        .bind(new.category_id)
        .bind(wallet_id)
        .bind(&note)
        .bind(new.occurred_on)
        .bind(new.source.as_str())
        .bind(new.created_by)
        .fetch_one(pool)
        .await;
        match res {
            Ok(id) => return get(pool, crypto, gid, id).await,
            Err(e) if is_short_id_collision(&e) => continue,
            Err(e) => return Err(e.into()),
        }
    }
    Err(AppError::Internal(anyhow::anyhow!(
        "could not generate a unique short_id"
    )))
}

pub async fn get(pool: &PgPool, crypto: &Crypto, gid: i64, id: i64) -> AppResult<TxView> {
    let row: TxRow = sqlx::query_as(&format!("{SELECT} WHERE t.group_id = $1 AND t.id = $2"))
        .bind(gid)
        .bind(id)
        .fetch_one(pool)
        .await?;
    row.into_view(crypto)
}

pub async fn get_by_short_id(
    pool: &PgPool,
    crypto: &Crypto,
    gid: i64,
    short_id: &str,
) -> AppResult<Option<TxView>> {
    let row: Option<TxRow> = sqlx::query_as(&format!(
        "{SELECT} WHERE t.group_id = $1 AND t.short_id = lower($2)"
    ))
    .bind(gid)
    .bind(short_id)
    .fetch_optional(pool)
    .await?;
    row.map(|r| r.into_view(crypto)).transpose()
}

pub async fn latest_by_user(
    pool: &PgPool,
    crypto: &Crypto,
    gid: i64,
    user_id: i64,
) -> AppResult<Option<TxView>> {
    let row: Option<TxRow> = sqlx::query_as(&format!(
        "{SELECT} WHERE t.group_id = $1 AND t.created_by = $2 \
         ORDER BY t.created_at DESC, t.id DESC LIMIT 1"
    ))
    .bind(gid)
    .bind(user_id)
    .fetch_optional(pool)
    .await?;
    row.map(|r| r.into_view(crypto)).transpose()
}

fn invalid_cursor() -> AppError {
    AppError::Validation(Msg::InvalidCursor)
}

fn parse_cursor(s: &str) -> AppResult<(NaiveDate, i64)> {
    let (date, id) = s.split_once('_').ok_or_else(invalid_cursor)?;
    Ok((
        date.parse().map_err(|_| invalid_cursor())?,
        id.parse().map_err(|_| invalid_cursor())?,
    ))
}

fn escape_like(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for c in s.chars() {
        if matches!(c, '\\' | '%' | '_') {
            out.push('\\');
        }
        out.push(c);
    }
    out
}

/// Appends `WHERE` + every filter condition of `f` (all but the cursor/limit).
/// Shared by [`list`] and [`list_for_export`] so both see exactly the same rows.
fn push_filters(qb: &mut QueryBuilder<'_, Postgres>, gid: i64, f: &TxFilter) {
    qb.push(" WHERE t.group_id = ").push_bind(gid);
    if let Some(k) = f.kind {
        qb.push(" AND t.kind = ").push_bind(k.as_str());
    }
    if let Some(v) = f.category_id {
        qb.push(" AND t.category_id = ").push_bind(v);
    }
    if let Some(v) = f.wallet_id {
        qb.push(" AND t.wallet_id = ").push_bind(v);
    }
    if let Some(v) = f.created_by {
        qb.push(" AND t.created_by = ").push_bind(v);
    }
    if let Some(v) = f.from {
        qb.push(" AND t.occurred_on >= ").push_bind(v);
    }
    if let Some(v) = f.to {
        qb.push(" AND t.occurred_on <= ").push_bind(v);
    }
    if let Some(q) = f.q.as_deref().map(str::trim).filter(|q| !q.is_empty()) {
        let pat = format!("%{}%", escape_like(q));
        qb.push(" AND (t.note ILIKE ")
            .push_bind(pat.clone())
            .push(" OR c.name ILIKE ")
            .push_bind(pat)
            .push(")");
    }
}

const ORDER: &str = " ORDER BY t.occurred_on DESC, t.id DESC LIMIT ";

pub async fn list(pool: &PgPool, crypto: &Crypto, gid: i64, f: &TxFilter) -> AppResult<TxPage> {
    let limit = f.limit.unwrap_or(DEFAULT_LIMIT).clamp(1, MAX_LIMIT);
    let cursor = f.cursor.as_deref().map(parse_cursor).transpose()?;

    let mut qb: QueryBuilder<Postgres> = QueryBuilder::new(SELECT);
    push_filters(&mut qb, gid, f);
    if let Some((date, id)) = cursor {
        qb.push(" AND (t.occurred_on, t.id) < (")
            .push_bind(date)
            .push(", ")
            .push_bind(id)
            .push(")");
    }
    qb.push(ORDER).push_bind(limit + 1);

    let rows: Vec<TxRow> = qb.build_query_as().fetch_all(pool).await?;
    let mut items = rows
        .into_iter()
        .map(|r| r.into_view(crypto))
        .collect::<AppResult<Vec<_>>>()?;
    let next_cursor = if items.len() as i64 > limit {
        items.truncate(limit as usize);
        items.last().map(|t| format!("{}_{}", t.occurred_on, t.id))
    } else {
        None
    };
    Ok(TxPage { items, next_cursor })
}

/// Up to `max` rows matching `f` (cursor/limit ignored), newest first, same
/// order as [`list`]. Callers pass `max + 1` to detect truncation.
pub async fn list_for_export(
    pool: &PgPool,
    crypto: &Crypto,
    gid: i64,
    f: &TxFilter,
    max: i64,
) -> AppResult<Vec<TxView>> {
    let mut qb: QueryBuilder<Postgres> = QueryBuilder::new(SELECT);
    push_filters(&mut qb, gid, f);
    qb.push(ORDER).push_bind(max.max(1));
    let rows: Vec<TxRow> = qb.build_query_as().fetch_all(pool).await?;
    rows.into_iter().map(|r| r.into_view(crypto)).collect()
}

pub async fn update(
    pool: &PgPool,
    crypto: &Crypto,
    gid: i64,
    id: i64,
    patch: TxPatch,
    actor_id: i64,
) -> AppResult<TxView> {
    if let Some(a) = patch.amount {
        validate_amount(a)?;
    }
    let note = patch.note.as_deref().map(clean_note).transpose()?;

    let mut tx = pool.begin().await?;
    let (cur_kind, cur_cat): (String, Option<i64>) = sqlx::query_as(
        "SELECT kind, category_id FROM transactions WHERE group_id = $1 AND id = $2 FOR UPDATE",
    )
    .bind(gid)
    .bind(id)
    .fetch_one(&mut *tx)
    .await?;
    let cur_kind: TxKind = cur_kind
        .parse()
        .map_err(|e| AppError::Internal(anyhow::anyhow!("{e}")))?;
    let kind = patch.kind.unwrap_or(cur_kind);

    let category_id = match patch.category_id {
        Some(Some(cid)) => {
            check_category(&mut tx, gid, cid, kind).await?;
            Some(cid)
        }
        Some(None) => None,
        // Untouched category survives unless the kind changed and no longer matches.
        None => match cur_cat {
            Some(cid) if kind != cur_kind => match categories::get_conn(&mut tx, gid, cid).await {
                Ok(c) if c.kind == kind => Some(cid),
                Ok(_) | Err(AppError::NotFound) => None,
                Err(e) => return Err(e),
            },
            other => other,
        },
    };
    if let Some(w) = patch.wallet_id {
        check_wallet(&mut tx, gid, w).await?;
    }

    sqlx::query(
        "UPDATE transactions SET kind = $3, category_id = $4, \
         amount = COALESCE($5, amount), wallet_id = COALESCE($6, wallet_id), \
         note = COALESCE($7, note), occurred_on = COALESCE($8, occurred_on), \
         updated_by = $9, updated_at = now() \
         WHERE group_id = $1 AND id = $2",
    )
    .bind(gid)
    .bind(id)
    .bind(kind.as_str())
    .bind(category_id)
    .bind(patch.amount)
    .bind(patch.wallet_id)
    .bind(note)
    .bind(patch.occurred_on)
    .bind(actor_id)
    .execute(&mut *tx)
    .await?;
    tx.commit().await?;
    get(pool, crypto, gid, id).await
}

/// How a transaction was deleted; stored with the archived row and logged.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DeletedVia {
    Web,
    Telegram,
    /// Removed by the app itself (an orphan transfer fee, a duplicate recurring entry).
    System,
}

impl DeletedVia {
    pub fn as_str(self) -> &'static str {
        match self {
            DeletedVia::Web => "web",
            DeletedVia::Telegram => "telegram",
            DeletedVia::System => "system",
        }
    }
}

/// Deletes a transaction, keeping a copy in `deleted_transactions` (30 days) so it can be
/// restored and so every delete leaves a trace.
pub async fn delete(
    pool: &PgPool,
    gid: i64,
    id: i64,
    deleted_by: Option<i64>,
    via: DeletedVia,
) -> AppResult<()> {
    let res = sqlx::query(
        "WITH d AS (DELETE FROM transactions WHERE group_id = $1 AND id = $2 RETURNING *) \
         INSERT INTO deleted_transactions (id, group_id, row_data, deleted_by, via) \
         SELECT d.id, d.group_id, to_jsonb(d), $3, $4 FROM d \
         ON CONFLICT (id) DO UPDATE SET row_data = EXCLUDED.row_data, \
           deleted_by = EXCLUDED.deleted_by, via = EXCLUDED.via, deleted_at = now()",
    )
    .bind(gid)
    .bind(id)
    .bind(deleted_by)
    .bind(via.as_str())
    .execute(pool)
    .await?;
    if res.rows_affected() == 0 {
        return Err(AppError::NotFound);
    }
    tracing::info!(
        group_id = gid,
        tx_id = id,
        deleted_by,
        via = via.as_str(),
        "transaction deleted"
    );
    Ok(())
}

/// Puts a deleted transaction back (same id and short code). Its wallet falls back to the
/// group's default wallet and its category to none when those were deleted meanwhile.
pub async fn restore(
    pool: &PgPool,
    crypto: &Crypto,
    gid: i64,
    id: i64,
    actor_id: i64,
) -> AppResult<TxView> {
    let mut tx = pool.begin().await?;
    let restored = sqlx::query(
        "WITH a AS (DELETE FROM deleted_transactions WHERE group_id = $1 AND id = $2 \
                    RETURNING row_data), \
              r AS (SELECT (jsonb_populate_record(NULL::transactions, a.row_data)).* FROM a) \
         INSERT INTO transactions (id, short_id, group_id, kind, amount, category_id, wallet_id, \
           note, occurred_on, source, raw_text, created_by, updated_by, created_at, updated_at, \
           recurring_id) \
         SELECT r.id, r.short_id, r.group_id, r.kind, r.amount, \
           (SELECT c.id FROM categories c WHERE c.id = r.category_id AND c.group_id = $1), \
           COALESCE((SELECT w.id FROM wallets w WHERE w.id = r.wallet_id AND w.group_id = $1), \
                    (SELECT w.id FROM wallets w WHERE w.group_id = $1 AND w.is_default)), \
           r.note, r.occurred_on, r.source, r.raw_text, r.created_by, $3, r.created_at, now(), \
           (SELECT rc.id FROM recurring rc WHERE rc.id = r.recurring_id \
              AND NOT EXISTS (SELECT 1 FROM transactions t \
                              WHERE t.recurring_id = rc.id AND t.occurred_on = r.occurred_on)) \
         FROM r",
    )
    .bind(gid)
    .bind(id)
    .bind(actor_id)
    .execute(&mut *tx)
    .await
    .map_err(
        |e| match e.as_database_error().and_then(|d| d.constraint()) {
            // Its short code was reused meanwhile; extremely unlikely, and then not restorable.
            Some("transactions_group_id_short_id_key") => AppError::NotFound,
            _ => e.into(),
        },
    )?;
    if restored.rows_affected() == 0 {
        return Err(AppError::NotFound);
    }
    tx.commit().await?;
    tracing::info!(
        group_id = gid,
        tx_id = id,
        restored_by = actor_id,
        "transaction restored"
    );
    get(pool, crypto, gid, id).await
}

/// Group that owns the transaction, if it exists. Callers must still verify
/// membership before touching the transaction.
pub async fn group_id_of(pool: &PgPool, id: i64) -> AppResult<Option<i64>> {
    Ok(
        sqlx::query_scalar("SELECT group_id FROM transactions WHERE id = $1")
            .bind(id)
            .fetch_optional(pool)
            .await?,
    )
}

use sqlx::PgPool;

use crate::{
    error::{AppError, AppResult},
    i18n::Lang,
    util::{random_token, sha256_hex},
};

const SESSION_TTL_DAYS: i32 = 30;
const MAGIC_LINK_TTL_MINUTES: i32 = 10;

/// Membuat session baru (TTL 30 hari). Hanya hash token yang disimpan.
pub async fn create(pool: &PgPool, user_id: i64) -> AppResult<String> {
    let token = random_token();
    sqlx::query(
        "INSERT INTO sessions (token_hash, user_id, expires_at) \
         VALUES ($1, $2, now() + make_interval(days => $3))",
    )
    .bind(sha256_hex(&token))
    .bind(user_id)
    .bind(SESSION_TTL_DAYS)
    .execute(pool)
    .await?;
    Ok(token)
}

/// User pemilik session; `None` kalau token tidak dikenal atau kedaluwarsa.
pub async fn user_for_token(pool: &PgPool, token: &str) -> AppResult<Option<i64>> {
    let id = sqlx::query_scalar(
        "SELECT user_id FROM sessions WHERE token_hash = $1 AND expires_at > now()",
    )
    .bind(sha256_hex(token))
    .fetch_optional(pool)
    .await?;
    Ok(id)
}

/// Language of the session's user; `None` when the token is unknown or expired.
pub async fn language_for_token(pool: &PgPool, token: &str) -> AppResult<Option<Lang>> {
    let lang: Option<String> = sqlx::query_scalar(
        "SELECT u.language FROM sessions s JOIN users u ON u.id = s.user_id \
         WHERE s.token_hash = $1 AND s.expires_at > now()",
    )
    .bind(sha256_hex(token))
    .fetch_optional(pool)
    .await?;
    Ok(lang.and_then(|l| l.parse().ok()))
}

pub async fn delete(pool: &PgPool, token: &str) -> AppResult<()> {
    sqlx::query("DELETE FROM sessions WHERE token_hash = $1")
        .bind(sha256_hex(token))
        .execute(pool)
        .await?;
    Ok(())
}

/// Magic link sekali pakai (TTL 10 menit).
pub async fn create_magic_link(pool: &PgPool, user_id: i64) -> AppResult<String> {
    let token = random_token();
    sqlx::query(
        "INSERT INTO magic_links (token_hash, user_id, expires_at) \
         VALUES ($1, $2, now() + make_interval(mins => $3))",
    )
    .bind(sha256_hex(&token))
    .bind(user_id)
    .bind(MAGIC_LINK_TTL_MINUTES)
    .execute(pool)
    .await?;
    Ok(token)
}

/// Menandai magic link terpakai secara atomik dan mengembalikan user-nya.
/// Kedaluwarsa, sudah dipakai, atau tidak dikenal → `Unauthorized`.
pub async fn consume_magic_link(pool: &PgPool, token: &str) -> AppResult<i64> {
    let id: Option<i64> = sqlx::query_scalar(
        "UPDATE magic_links SET used_at = now() \
         WHERE token_hash = $1 AND used_at IS NULL AND expires_at > now() \
         RETURNING user_id",
    )
    .bind(sha256_hex(token))
    .fetch_optional(pool)
    .await?;
    id.ok_or(AppError::Unauthorized)
}

const TELEGRAM_LINK_TTL_MINUTES: i32 = 15;

/// One-time code for connecting Telegram to `user_id` (TTL 15 minutes).
pub async fn create_telegram_link(pool: &PgPool, user_id: i64) -> AppResult<String> {
    let token = random_token();
    sqlx::query(
        "INSERT INTO telegram_links (token_hash, user_id, expires_at) \
         VALUES ($1, $2, now() + make_interval(mins => $3))",
    )
    .bind(sha256_hex(&token))
    .bind(user_id)
    .bind(TELEGRAM_LINK_TTL_MINUTES)
    .execute(pool)
    .await?;
    Ok(token)
}

/// Uses up a Telegram link code; `None` when unknown, used or expired.
pub async fn consume_telegram_link(pool: &PgPool, token: &str) -> AppResult<Option<i64>> {
    let id = sqlx::query_scalar(
        "UPDATE telegram_links SET used_at = now() \
         WHERE token_hash = $1 AND used_at IS NULL AND expires_at > now() \
         RETURNING user_id",
    )
    .bind(sha256_hex(token))
    .fetch_optional(pool)
    .await?;
    Ok(id)
}

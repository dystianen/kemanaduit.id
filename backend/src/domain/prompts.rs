use chrono::{DateTime, Utc};
use serde_json::Value;
use sqlx::{FromRow, PgPool};

use crate::error::AppResult;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PromptKind {
    Category,
    Keyword,
}

impl PromptKind {
    pub fn as_str(self) -> &'static str {
        match self {
            PromptKind::Category => "category",
            PromptKind::Keyword => "keyword",
        }
    }
}

#[derive(Debug, Clone, FromRow)]
pub struct Prompt {
    pub id: i64,
    pub user_id: i64,
    pub group_id: i64,
    pub kind: String,
    pub payload: Value,
    pub expires_at: DateTime<Utc>,
}

impl Prompt {
    pub fn is_kind(&self, kind: PromptKind) -> bool {
        self.kind == kind.as_str()
    }
}

pub async fn create(
    pool: &PgPool,
    user_id: i64,
    gid: i64,
    kind: PromptKind,
    payload: Value,
    expires_at: DateTime<Utc>,
) -> AppResult<i64> {
    let id = sqlx::query_scalar(
        "INSERT INTO pending_prompts (user_id, group_id, kind, payload, expires_at) \
         VALUES ($1, $2, $3, $4, $5) RETURNING id",
    )
    .bind(user_id)
    .bind(gid)
    .bind(kind.as_str())
    .bind(payload)
    .bind(expires_at)
    .fetch_one(pool)
    .await?;
    Ok(id)
}

/// Atomically removes and returns the prompt, so a double tap can only win once.
/// Expiry is checked by the caller.
pub async fn take(pool: &PgPool, id: i64, user_id: i64) -> AppResult<Option<Prompt>> {
    let p = sqlx::query_as(
        "DELETE FROM pending_prompts WHERE id = $1 AND user_id = $2 \
         RETURNING id, user_id, group_id, kind, payload, expires_at",
    )
    .bind(id)
    .bind(user_id)
    .fetch_optional(pool)
    .await?;
    Ok(p)
}

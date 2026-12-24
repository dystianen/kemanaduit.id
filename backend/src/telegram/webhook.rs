use axum::{
    body::Bytes,
    extract::State,
    http::{HeaderMap, StatusCode},
    routing::post,
    Router,
};

use super::{handler, types::Update};
use crate::state::AppState;

pub fn router() -> Router<AppState> {
    Router::new().route("/telegram/webhook", post(webhook))
}

fn constant_time_eq(a: &[u8], b: &[u8]) -> bool {
    let mut diff = a.len() ^ b.len();
    for i in 0..a.len().max(b.len()) {
        diff |= usize::from(a.get(i).copied().unwrap_or(0) ^ b.get(i).copied().unwrap_or(0));
    }
    diff == 0
}

async fn webhook(State(state): State<AppState>, headers: HeaderMap, body: Bytes) -> StatusCode {
    let provided = headers
        .get("X-Telegram-Bot-Api-Secret-Token")
        .map(|v| v.as_bytes())
        .unwrap_or_default();
    let expected = state.config.webhook_secret.as_bytes();
    if expected.is_empty() || !constant_time_eq(provided, expected) {
        return StatusCode::UNAUTHORIZED;
    }
    let update: Update = match serde_json::from_slice(&body) {
        Ok(u) => u,
        Err(e) => {
            tracing::warn!("unparseable telegram update: {e}");
            return StatusCode::OK;
        }
    };
    if let Err(e) = process_update(&state, update).await {
        tracing::error!("telegram update failed: {e:#}");
    }
    StatusCode::OK
}

/// De-duplicates by `update_id`, then hands the update to the handler.
pub async fn process_update(state: &AppState, update: Update) -> anyhow::Result<()> {
    let inserted =
        sqlx::query("INSERT INTO tg_updates (update_id) VALUES ($1) ON CONFLICT DO NOTHING")
            .bind(update.update_id)
            .execute(&state.pool)
            .await?
            .rows_affected();
    if inserted == 0 {
        return Ok(());
    }
    handler::handle_update(state, update).await
}

use axum::{
    body::Bytes,
    extract::State,
    http::{HeaderMap, StatusCode},
    routing::post,
    Router,
};

use super::{handler, types::Update};
use crate::{domain::tg_updates, state::AppState};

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
            // Only the position: serde messages can quote user-supplied values.
            tracing::warn!(
                category = ?e.classify(),
                line = e.line(),
                column = e.column(),
                "unparseable telegram update"
            );
            return StatusCode::OK;
        }
    };
    match claim(&state, update.update_id).await {
        // Dedup bookkeeping failed: let Telegram retry the update later.
        Err(e) => {
            tracing::error!("telegram update dedup failed: {e:#}");
            return StatusCode::INTERNAL_SERVER_ERROR;
        }
        Ok(false) => return StatusCode::OK,
        Ok(true) => {}
    }
    // Processing errors are not retried: the update is already claimed.
    if let Err(e) = handler::handle_update(&state, update).await {
        tracing::error!("telegram update failed: {e:#}");
    }
    StatusCode::OK
}

async fn claim(state: &AppState, update_id: i64) -> anyhow::Result<bool> {
    tg_updates::claim(&state.pool, update_id)
        .await
        .map_err(super::record::app_err)
}

/// De-duplicates by `update_id`, then hands the update to the handler.
pub async fn process_update(state: &AppState, update: Update) -> anyhow::Result<()> {
    if !claim(state, update.update_id).await? {
        return Ok(());
    }
    handler::handle_update(state, update).await
}

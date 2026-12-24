use axum::{
    extract::{Path, State},
    Json,
};
use base64::{engine::general_purpose::STANDARD, Engine};
use chrono::Utc;
use serde::{Deserialize, Serialize};

use super::extract::{ApiJson, CurrentUser};
use crate::{
    ai::{self, MAX_IMAGE_BYTES},
    domain::{
        categories, groups, period,
        receipts::{self, TxDraft},
    },
    error::{AppError, AppResult},
    i18n::Msg,
    state::AppState,
};

#[derive(Deserialize)]
pub struct ScanBody {
    /// Base64 image (no `data:` prefix).
    image: String,
    mime: String,
}

#[derive(Serialize)]
pub struct ScanResult {
    /// `null` when no total could be read.
    draft: Option<TxDraft>,
    merchant: Option<String>,
}

/// Reads a receipt image and returns a prefilled expense. Nothing is saved:
/// the dashboard shows the draft in the transaction form for the user to
/// check. 503 when scanning is not configured, 429 over the daily quota.
pub async fn scan(
    State(state): State<AppState>,
    cu: CurrentUser,
    Path(gid): Path<i64>,
    ApiJson(body): ApiJson<ScanBody>,
) -> AppResult<Json<ScanResult>> {
    groups::require_member(&state.pool, gid, cu.user.id).await?;
    let reader = state
        .receipts
        .clone()
        .ok_or(AppError::Unavailable(Msg::ReceiptOff))?;
    if !ai::supported_mime(&body.mime) {
        return Err(AppError::Validation(Msg::ReceiptImage));
    }
    let image = STANDARD
        .decode(body.image.trim())
        .map_err(|_| AppError::Validation(Msg::ReceiptImage))?;
    if image.is_empty() || image.len() > MAX_IMAGE_BYTES {
        return Err(AppError::Validation(Msg::ReceiptImage));
    }
    let now = (state.clock)();
    if !receipts::take_quota(&state.pool, cu.user.id, now).await? {
        return Err(AppError::TooManyRequests(Msg::ReceiptLimit));
    }
    let cats = categories::list(&state.pool, gid).await?;
    let draft = reader
        .read(&image, &body.mime, &receipts::expense_names(&cats))
        .await
        .map_err(|e| {
            tracing::warn!(error = %e, "receipt read failed");
            AppError::Unavailable(Msg::ReceiptFailed)
        })?;
    let refs = categories::refs(&state.pool, gid).await?;
    let today = period::today_in(&cu.user.timezone, Utc::now());
    let lang = cu.user.language;
    Ok(Json(ScanResult {
        draft: receipts::to_tx_draft(&draft, &cats, &refs, today, receipts::fallback_note(lang)),
        merchant: draft.merchant,
    }))
}

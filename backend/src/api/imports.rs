use axum::{
    extract::{Path, State},
    http::StatusCode,
    Json,
};
use base64::{engine::general_purpose::STANDARD, Engine};
use chrono::NaiveDate;
use serde::{Deserialize, Serialize};

use super::extract::{ApiJson, CurrentUser};
use crate::{
    ai::{self, StatementRow, MAX_STATEMENT_BYTES},
    domain::{
        groups,
        imports::{self, ImportItem, ImportRow},
        period, receipts,
    },
    error::{AppError, AppResult},
    i18n::Msg,
    state::AppState,
};

#[derive(Deserialize)]
pub struct RawRow {
    date: NaiveDate,
    description: String,
    /// Signed rupiah: negative = money out.
    amount: i64,
}

#[derive(Deserialize)]
pub struct PrepareBody {
    rows: Vec<RawRow>,
}

#[derive(Serialize)]
pub struct Preview {
    rows: Vec<ImportRow>,
}

/// Rows parsed in the browser (CSV) → preview with categories and duplicates.
pub async fn prepare(
    State(state): State<AppState>,
    cu: CurrentUser,
    Path(gid): Path<i64>,
    ApiJson(body): ApiJson<PrepareBody>,
) -> AppResult<Json<Preview>> {
    groups::require_member(&state.pool, gid, cu.user.id).await?;
    let rows = body
        .rows
        .into_iter()
        .map(|r| StatementRow {
            date: r.date,
            description: r.description,
            amount: r.amount,
        })
        .collect();
    Ok(Json(Preview {
        rows: imports::prepare(&state.pool, gid, rows).await?,
    }))
}

#[derive(Deserialize)]
pub struct ScanBody {
    /// Base64 file (no `data:` prefix).
    file: String,
    mime: String,
}

/// A statement PDF or screenshot read by the AI reader → preview. Uses the
/// receipt scan quota. Nothing is saved.
pub async fn scan(
    State(state): State<AppState>,
    cu: CurrentUser,
    Path(gid): Path<i64>,
    ApiJson(body): ApiJson<ScanBody>,
) -> AppResult<Json<Preview>> {
    groups::require_member(&state.pool, gid, cu.user.id).await?;
    let reader = state
        .receipts
        .clone()
        .ok_or(AppError::Unavailable(Msg::ReceiptOff))?;
    if !ai::supported_statement_mime(&body.mime) {
        return Err(AppError::Validation(Msg::ImportFile));
    }
    let file = STANDARD
        .decode(body.file.trim())
        .map_err(|_| AppError::Validation(Msg::ImportFile))?;
    if file.is_empty() || file.len() > MAX_STATEMENT_BYTES {
        return Err(AppError::Validation(Msg::ImportFile));
    }
    let now = (state.clock)();
    if !receipts::take_quota(&state.pool, cu.user.id, now).await? {
        return Err(AppError::TooManyRequests(Msg::ReceiptLimit));
    }
    let today = period::today_in(&cu.user.timezone, now);
    let rows = reader
        .read_statement(&file, &body.mime, today)
        .await
        .map_err(|e| {
            tracing::warn!(error = %e, "statement read failed");
            AppError::Unavailable(Msg::ImportFailed)
        })?;
    Ok(Json(Preview {
        rows: imports::prepare(&state.pool, gid, rows).await?,
    }))
}

#[derive(Deserialize)]
pub struct CommitBody {
    #[serde(default)]
    wallet_id: Option<i64>,
    items: Vec<ImportItem>,
}

#[derive(Serialize)]
pub struct Committed {
    created: usize,
}

pub async fn commit(
    State(state): State<AppState>,
    cu: CurrentUser,
    Path(gid): Path<i64>,
    ApiJson(body): ApiJson<CommitBody>,
) -> AppResult<(StatusCode, Json<Committed>)> {
    groups::require_member(&state.pool, gid, cu.user.id).await?;
    let created = imports::commit(
        &state.pool,
        &state.crypto,
        gid,
        cu.user.id,
        body.wallet_id,
        body.items,
    )
    .await?;
    if created > 0 {
        let now = (state.clock)();
        let key = format!("import:{}", now.timestamp_micros());
        crate::domain::progress::reward_logged(
            &state.pool,
            &cu.user,
            crate::domain::progress::Action::Record { key },
            now,
        )
        .await;
    }
    Ok((StatusCode::CREATED, Json(Committed { created })))
}

use axum::{
    extract::{Path, State},
    http::StatusCode,
    Json,
};
use serde::Deserialize;

use super::extract::{ApiJson, CurrentUser};
use crate::{
    domain::{
        groups,
        notifications::{self, Feed},
        period::today_in,
    },
    error::AppResult,
    state::AppState,
};

/// `GET /groups/{gid}/notifications`: the header bell.
pub async fn list(
    State(state): State<AppState>,
    cu: CurrentUser,
    Path(gid): Path<i64>,
) -> AppResult<Json<Feed>> {
    groups::require_member(&state.pool, gid, cu.user.id).await?;
    let today = today_in(&cu.user.timezone, (state.clock)());
    let start = u32::try_from(cu.user.period_start_day).unwrap_or(1);
    Ok(Json(
        notifications::feed(&state.pool, gid, cu.user.id, today, start).await?,
    ))
}

#[derive(Debug, Deserialize)]
pub struct ReadBody {
    pub keys: Vec<String>,
}

/// `POST /notifications/read {keys}`: marks notifications as seen.
pub async fn mark_read(
    State(state): State<AppState>,
    cu: CurrentUser,
    ApiJson(body): ApiJson<ReadBody>,
) -> AppResult<StatusCode> {
    notifications::mark_read(&state.pool, cu.user.id, &body.keys).await?;
    Ok(StatusCode::NO_CONTENT)
}

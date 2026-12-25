//! Weekly savings challenges: one per user per group (Personal, family…).

use axum::{
    extract::{Path, State},
    http::StatusCode,
    Json,
};
use serde::Deserialize;

use super::extract::{ApiJson, CurrentUser};
use crate::{
    domain::{
        challenges::{self, Challenge, MemberWeek, WeekState},
        groups,
    },
    error::AppResult,
    state::AppState,
};

pub async fn get(
    State(state): State<AppState>,
    cu: CurrentUser,
    Path(gid): Path<i64>,
) -> AppResult<Json<WeekState>> {
    groups::require_member(&state.pool, gid, cu.user.id).await?;
    Ok(Json(
        challenges::state(&state.pool, &cu.user, gid, (state.clock)()).await?,
    ))
}

#[derive(Deserialize)]
pub struct PickBody {
    option: usize,
}

pub async fn pick(
    State(state): State<AppState>,
    cu: CurrentUser,
    Path(gid): Path<i64>,
    ApiJson(body): ApiJson<PickBody>,
) -> AppResult<(StatusCode, Json<Challenge>)> {
    groups::require_member(&state.pool, gid, cu.user.id).await?;
    let c = challenges::pick(&state.pool, &cu.user, gid, body.option, (state.clock)()).await?;
    Ok((StatusCode::CREATED, Json(c)))
}

/// Each member's challenge and spending pace in a group.
pub async fn board(
    State(state): State<AppState>,
    cu: CurrentUser,
    Path(gid): Path<i64>,
) -> AppResult<Json<Vec<MemberWeek>>> {
    groups::require_member(&state.pool, gid, cu.user.id).await?;
    Ok(Json(
        challenges::board(&state.pool, &state.crypto, gid, (state.clock)()).await?,
    ))
}

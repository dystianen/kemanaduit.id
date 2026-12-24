use axum::{
    extract::{Path, State},
    http::StatusCode,
    Json,
};
use serde::Deserialize;

use super::extract::{ApiJson, CurrentUser};
use crate::{
    domain::{
        goals::{self, Goal, GoalEntry, GoalInput},
        groups,
    },
    error::AppResult,
    state::AppState,
};

pub async fn list(
    State(state): State<AppState>,
    cu: CurrentUser,
    Path(gid): Path<i64>,
) -> AppResult<Json<Vec<Goal>>> {
    groups::require_member(&state.pool, gid, cu.user.id).await?;
    Ok(Json(goals::list(&state.pool, gid).await?))
}

pub async fn create(
    State(state): State<AppState>,
    cu: CurrentUser,
    Path(gid): Path<i64>,
    ApiJson(input): ApiJson<GoalInput>,
) -> AppResult<(StatusCode, Json<Goal>)> {
    groups::require_member(&state.pool, gid, cu.user.id).await?;
    let goal = goals::create(&state.pool, gid, cu.user.id, input).await?;
    Ok((StatusCode::CREATED, Json(goal)))
}

pub async fn update(
    State(state): State<AppState>,
    cu: CurrentUser,
    Path((gid, id)): Path<(i64, i64)>,
    ApiJson(input): ApiJson<GoalInput>,
) -> AppResult<Json<Goal>> {
    groups::require_member(&state.pool, gid, cu.user.id).await?;
    Ok(Json(goals::update(&state.pool, gid, id, input).await?))
}

pub async fn delete(
    State(state): State<AppState>,
    cu: CurrentUser,
    Path((gid, id)): Path<(i64, i64)>,
) -> AppResult<StatusCode> {
    groups::require_member(&state.pool, gid, cu.user.id).await?;
    goals::delete(&state.pool, gid, id).await?;
    Ok(StatusCode::NO_CONTENT)
}

#[derive(Deserialize)]
pub struct EntryBody {
    /// Positive = deposit, negative = withdrawal.
    amount: i64,
    #[serde(default)]
    note: String,
}

pub async fn entries(
    State(state): State<AppState>,
    cu: CurrentUser,
    Path((gid, id)): Path<(i64, i64)>,
) -> AppResult<Json<Vec<GoalEntry>>> {
    groups::require_member(&state.pool, gid, cu.user.id).await?;
    Ok(Json(goals::entries(&state.pool, gid, id).await?))
}

pub async fn add_entry(
    State(state): State<AppState>,
    cu: CurrentUser,
    Path((gid, id)): Path<(i64, i64)>,
    ApiJson(body): ApiJson<EntryBody>,
) -> AppResult<(StatusCode, Json<Goal>)> {
    groups::require_member(&state.pool, gid, cu.user.id).await?;
    let goal = goals::add_entry(&state.pool, gid, id, cu.user.id, body.amount, &body.note).await?;
    Ok((StatusCode::CREATED, Json(goal)))
}

pub async fn delete_entry(
    State(state): State<AppState>,
    cu: CurrentUser,
    Path((gid, id, entry)): Path<(i64, i64, i64)>,
) -> AppResult<Json<Goal>> {
    groups::require_member(&state.pool, gid, cu.user.id).await?;
    Ok(Json(
        goals::delete_entry(&state.pool, gid, id, entry).await?,
    ))
}

use axum::{
    extract::{Path, State},
    http::StatusCode,
    Json,
};

use super::extract::{ApiJson, CurrentUser};
use crate::{
    domain::{
        groups,
        wallets::{self, Wallet, WalletInput},
    },
    error::AppResult,
    state::AppState,
};

pub async fn list(
    State(state): State<AppState>,
    cu: CurrentUser,
    Path(gid): Path<i64>,
) -> AppResult<Json<Vec<Wallet>>> {
    groups::require_member(&state.pool, gid, cu.user.id).await?;
    Ok(Json(wallets::list(&state.pool, gid).await?))
}

pub async fn create(
    State(state): State<AppState>,
    cu: CurrentUser,
    Path(gid): Path<i64>,
    ApiJson(input): ApiJson<WalletInput>,
) -> AppResult<(StatusCode, Json<Wallet>)> {
    groups::require_member(&state.pool, gid, cu.user.id).await?;
    let wallet = wallets::create(&state.pool, gid, input).await?;
    Ok((StatusCode::CREATED, Json(wallet)))
}

pub async fn update(
    State(state): State<AppState>,
    cu: CurrentUser,
    Path((gid, id)): Path<(i64, i64)>,
    ApiJson(input): ApiJson<WalletInput>,
) -> AppResult<Json<Wallet>> {
    groups::require_member(&state.pool, gid, cu.user.id).await?;
    Ok(Json(wallets::update(&state.pool, gid, id, input).await?))
}

pub async fn delete(
    State(state): State<AppState>,
    cu: CurrentUser,
    Path((gid, id)): Path<(i64, i64)>,
) -> AppResult<StatusCode> {
    groups::require_member(&state.pool, gid, cu.user.id).await?;
    wallets::delete(&state.pool, gid, id).await?;
    Ok(StatusCode::NO_CONTENT)
}

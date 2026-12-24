use axum::{
    extract::{Path, State},
    http::StatusCode,
    Json,
};

use serde::Deserialize;

use super::extract::{ApiJson, CurrentUser};
use crate::{
    domain::{
        budgets,
        categories::{self, Category, CategoryInput},
        groups,
    },
    error::AppResult,
    state::AppState,
};

pub async fn list(
    State(state): State<AppState>,
    cu: CurrentUser,
    Path(gid): Path<i64>,
) -> AppResult<Json<Vec<Category>>> {
    groups::require_member(&state.pool, gid, cu.user.id).await?;
    Ok(Json(categories::list(&state.pool, gid).await?))
}

pub async fn create(
    State(state): State<AppState>,
    cu: CurrentUser,
    Path(gid): Path<i64>,
    ApiJson(input): ApiJson<CategoryInput>,
) -> AppResult<(StatusCode, Json<Category>)> {
    groups::require_member(&state.pool, gid, cu.user.id).await?;
    let cat = categories::create(&state.pool, gid, input).await?;
    Ok((StatusCode::CREATED, Json(cat)))
}

pub async fn update(
    State(state): State<AppState>,
    cu: CurrentUser,
    Path((gid, id)): Path<(i64, i64)>,
    ApiJson(input): ApiJson<CategoryInput>,
) -> AppResult<Json<Category>> {
    groups::require_member(&state.pool, gid, cu.user.id).await?;
    Ok(Json(categories::update(&state.pool, gid, id, input).await?))
}

pub async fn delete(
    State(state): State<AppState>,
    cu: CurrentUser,
    Path((gid, id)): Path<(i64, i64)>,
) -> AppResult<StatusCode> {
    groups::require_member(&state.pool, gid, cu.user.id).await?;
    categories::delete(&state.pool, gid, id).await?;
    Ok(StatusCode::NO_CONTENT)
}

#[derive(Deserialize)]
pub struct BudgetBody {
    /// Monthly budget in rupiah; `null` removes it.
    amount: Option<i64>,
}

pub async fn set_budget(
    State(state): State<AppState>,
    cu: CurrentUser,
    Path((gid, id)): Path<(i64, i64)>,
    ApiJson(body): ApiJson<BudgetBody>,
) -> AppResult<Json<Category>> {
    groups::require_member(&state.pool, gid, cu.user.id).await?;
    Ok(Json(budgets::set(&state.pool, gid, id, body.amount).await?))
}

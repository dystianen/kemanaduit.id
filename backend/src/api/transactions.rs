use axum::{
    extract::{rejection::QueryRejection, Path, Query, State},
    http::StatusCode,
    Json,
};
use chrono::{NaiveDate, Utc};
use serde::Deserialize;

use super::extract::{ApiJson, CurrentUser};
use crate::{
    domain::{
        groups, period,
        transactions::{self, NewTx, TxFilter, TxPage, TxPatch, TxView},
        types::{Source, TxKind},
    },
    error::{AppError, AppResult},
    state::AppState,
};

#[derive(Debug, Deserialize)]
pub struct CreateBody {
    pub kind: TxKind,
    pub amount: i64,
    pub category_id: Option<i64>,
    pub wallet_id: Option<i64>,
    #[serde(default)]
    pub note: String,
    pub occurred_on: Option<NaiveDate>,
}

pub async fn list(
    State(state): State<AppState>,
    cu: CurrentUser,
    Path(gid): Path<i64>,
    query: Result<Query<TxFilter>, QueryRejection>,
) -> AppResult<Json<TxPage>> {
    groups::require_member(&state.pool, gid, cu.user.id).await?;
    let Query(filter) = query.map_err(|e| AppError::Validation(e.body_text()))?;
    Ok(Json(transactions::list(&state.pool, gid, &filter).await?))
}

pub async fn create(
    State(state): State<AppState>,
    cu: CurrentUser,
    Path(gid): Path<i64>,
    ApiJson(body): ApiJson<CreateBody>,
) -> AppResult<(StatusCode, Json<TxView>)> {
    groups::require_member(&state.pool, gid, cu.user.id).await?;
    let occurred_on = body
        .occurred_on
        .unwrap_or_else(|| period::today_in(&cu.user.timezone, Utc::now()));
    let new = NewTx {
        kind: body.kind,
        amount: body.amount,
        category_id: body.category_id,
        wallet_id: body.wallet_id,
        note: body.note,
        occurred_on,
        source: Source::Web,
        raw_text: None,
        created_by: cu.user.id,
    };
    let tx = transactions::create(&state.pool, gid, new).await?;
    Ok((StatusCode::CREATED, Json(tx)))
}

pub async fn get(
    State(state): State<AppState>,
    cu: CurrentUser,
    Path((gid, id)): Path<(i64, i64)>,
) -> AppResult<Json<TxView>> {
    groups::require_member(&state.pool, gid, cu.user.id).await?;
    Ok(Json(transactions::get(&state.pool, gid, id).await?))
}

pub async fn update(
    State(state): State<AppState>,
    cu: CurrentUser,
    Path((gid, id)): Path<(i64, i64)>,
    ApiJson(patch): ApiJson<TxPatch>,
) -> AppResult<Json<TxView>> {
    groups::require_member(&state.pool, gid, cu.user.id).await?;
    Ok(Json(
        transactions::update(&state.pool, gid, id, patch, cu.user.id).await?,
    ))
}

pub async fn delete(
    State(state): State<AppState>,
    cu: CurrentUser,
    Path((gid, id)): Path<(i64, i64)>,
) -> AppResult<StatusCode> {
    groups::require_member(&state.pool, gid, cu.user.id).await?;
    transactions::delete(&state.pool, gid, id).await?;
    Ok(StatusCode::NO_CONTENT)
}

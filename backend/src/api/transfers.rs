use axum::{
    extract::{Path, State},
    http::StatusCode,
    Json,
};

use super::extract::{ApiJson, ApiQuery, CurrentUser};
use crate::{
    domain::{
        groups,
        transfers::{self, Transfer, TransferFilter, TransferInput},
        types::Source,
    },
    error::AppResult,
    i18n::plans as txt,
    state::AppState,
};

pub async fn list(
    State(state): State<AppState>,
    cu: CurrentUser,
    Path(gid): Path<i64>,
    ApiQuery(filter): ApiQuery<TransferFilter>,
) -> AppResult<Json<Vec<Transfer>>> {
    groups::require_member(&state.pool, gid, cu.user.id).await?;
    Ok(Json(
        transfers::list(&state.pool, &state.crypto, gid, &filter).await?,
    ))
}

pub async fn create(
    State(state): State<AppState>,
    cu: CurrentUser,
    Path(gid): Path<i64>,
    ApiJson(input): ApiJson<TransferInput>,
) -> AppResult<(StatusCode, Json<Transfer>)> {
    groups::require_member(&state.pool, gid, cu.user.id).await?;
    let t = transfers::create(
        &state.pool,
        &state.crypto,
        gid,
        input,
        Source::Web,
        cu.user.id,
        &txt::fee_note(cu.user.language),
    )
    .await?;
    crate::domain::progress::reward_logged(
        &state.pool,
        &cu.user,
        crate::domain::progress::Action::Record {
            key: format!("transfer:{}", t.id),
        },
        (state.clock)(),
    )
    .await;
    Ok((StatusCode::CREATED, Json(t)))
}

pub async fn update(
    State(state): State<AppState>,
    cu: CurrentUser,
    Path((gid, id)): Path<(i64, i64)>,
    ApiJson(input): ApiJson<TransferInput>,
) -> AppResult<Json<Transfer>> {
    groups::require_member(&state.pool, gid, cu.user.id).await?;
    Ok(Json(
        transfers::update(
            &state.pool,
            &state.crypto,
            gid,
            id,
            input,
            cu.user.id,
            &txt::fee_note(cu.user.language),
        )
        .await?,
    ))
}

pub async fn delete(
    State(state): State<AppState>,
    cu: CurrentUser,
    Path((gid, id)): Path<(i64, i64)>,
) -> AppResult<StatusCode> {
    groups::require_member(&state.pool, gid, cu.user.id).await?;
    transfers::delete(&state.pool, gid, id).await?;
    Ok(StatusCode::NO_CONTENT)
}

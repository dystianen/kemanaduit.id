use axum::{
    extract::{Path, State},
    http::StatusCode,
    Json,
};
use serde::Serialize;

use super::extract::{ApiJson, CurrentUser};
use crate::{
    domain::{
        groups, period,
        recurring::{self, Recurring, RecurringInput},
        transactions::TxView,
    },
    error::AppResult,
    state::AppState,
};

pub async fn list(
    State(state): State<AppState>,
    cu: CurrentUser,
    Path(gid): Path<i64>,
) -> AppResult<Json<Vec<Recurring>>> {
    groups::require_member(&state.pool, gid, cu.user.id).await?;
    Ok(Json(recurring::list(&state.pool, gid).await?))
}

pub async fn create(
    State(state): State<AppState>,
    cu: CurrentUser,
    Path(gid): Path<i64>,
    ApiJson(input): ApiJson<RecurringInput>,
) -> AppResult<(StatusCode, Json<Recurring>)> {
    groups::require_member(&state.pool, gid, cu.user.id).await?;
    let r = recurring::create(&state.pool, gid, cu.user.id, input).await?;
    Ok((StatusCode::CREATED, Json(r)))
}

pub async fn update(
    State(state): State<AppState>,
    cu: CurrentUser,
    Path((gid, id)): Path<(i64, i64)>,
    ApiJson(input): ApiJson<RecurringInput>,
) -> AppResult<Json<Recurring>> {
    groups::require_member(&state.pool, gid, cu.user.id).await?;
    Ok(Json(recurring::update(&state.pool, gid, id, input).await?))
}

pub async fn delete(
    State(state): State<AppState>,
    cu: CurrentUser,
    Path((gid, id)): Path<(i64, i64)>,
) -> AppResult<StatusCode> {
    groups::require_member(&state.pool, gid, cu.user.id).await?;
    recurring::delete(&state.pool, gid, id).await?;
    Ok(StatusCode::NO_CONTENT)
}

#[derive(Serialize)]
pub struct Recorded {
    recurring: Recurring,
    /// `null` when that occurrence had already been recorded.
    transaction: Option<TxView>,
}

/// Records the pending occurrence now and moves the schedule on.
pub async fn record(
    State(state): State<AppState>,
    cu: CurrentUser,
    Path((gid, id)): Path<(i64, i64)>,
) -> AppResult<(StatusCode, Json<Recorded>)> {
    groups::require_member(&state.pool, gid, cu.user.id).await?;
    let today = period::today_in(&cu.user.timezone, (state.clock)());
    let due = recurring::get(&state.pool, gid, id).await?.next_on;
    let (recurring, transaction) =
        recurring::record_now(&state.pool, &state.crypto, gid, id, cu.user.id, today).await?;
    if transaction.is_some() {
        let action = crate::domain::progress::Action::Bill {
            recurring_id: id,
            due,
        };
        crate::domain::progress::reward_logged(&state.pool, &cu.user, action, (state.clock)())
            .await;
    }
    Ok((
        StatusCode::CREATED,
        Json(Recorded {
            recurring,
            transaction,
        }),
    ))
}

/// Skips the pending occurrence without recording it.
pub async fn skip(
    State(state): State<AppState>,
    cu: CurrentUser,
    Path((gid, id)): Path<(i64, i64)>,
) -> AppResult<Json<Recurring>> {
    groups::require_member(&state.pool, gid, cu.user.id).await?;
    Ok(Json(recurring::skip(&state.pool, gid, id).await?))
}

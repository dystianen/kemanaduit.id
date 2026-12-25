//! XP, level and streak of the signed-in user, and of a group's members.

use super::extract::CurrentUser;
use crate::{
    domain::{
        groups,
        progress::{self, MemberProgress, Progress},
    },
    error::AppResult,
    state::AppState,
};
use axum::{
    extract::{Path, State},
    Json,
};

pub async fn mine(State(state): State<AppState>, cu: CurrentUser) -> AppResult<Json<Progress>> {
    Ok(Json(
        progress::get(&state.pool, &cu.user, (state.clock)()).await?,
    ))
}

pub async fn group(
    State(state): State<AppState>,
    cu: CurrentUser,
    Path(gid): Path<i64>,
) -> AppResult<Json<Vec<MemberProgress>>> {
    groups::require_member(&state.pool, gid, cu.user.id).await?;
    Ok(Json(
        progress::for_group(&state.pool, &state.crypto, gid, (state.clock)()).await?,
    ))
}

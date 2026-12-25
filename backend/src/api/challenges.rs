//! Weekly savings challenges of the signed-in user.

use axum::{extract::State, http::StatusCode, Json};
use serde::Deserialize;

use super::extract::{ApiJson, CurrentUser};
use crate::{
    domain::challenges::{self, Challenge, WeekState},
    error::AppResult,
    state::AppState,
};

pub async fn get(State(state): State<AppState>, cu: CurrentUser) -> AppResult<Json<WeekState>> {
    Ok(Json(
        challenges::state(&state.pool, &cu.user, (state.clock)()).await?,
    ))
}

#[derive(Deserialize)]
pub struct PickBody {
    option: usize,
}

pub async fn pick(
    State(state): State<AppState>,
    cu: CurrentUser,
    ApiJson(body): ApiJson<PickBody>,
) -> AppResult<(StatusCode, Json<Challenge>)> {
    let c = challenges::pick(&state.pool, &cu.user, body.option, (state.clock)()).await?;
    Ok((StatusCode::CREATED, Json(c)))
}

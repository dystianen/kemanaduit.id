use axum::{
    extract::{Path, State},
    Json,
};
use serde::Deserialize;

use super::extract::{ApiQuery, CurrentUser};
use crate::{
    domain::{
        afford::{self, Assessment},
        groups,
        period::today_in,
        transactions::validate_amount,
    },
    error::AppResult,
    state::AppState,
};

#[derive(Debug, Deserialize)]
pub struct AffordQuery {
    pub amount: i64,
    #[serde(default)]
    pub item: String,
}

/// `GET /groups/{gid}/afford?amount=800000&item=sepatu`: read-only.
pub async fn check(
    State(state): State<AppState>,
    cu: CurrentUser,
    Path(gid): Path<i64>,
    ApiQuery(q): ApiQuery<AffordQuery>,
) -> AppResult<Json<Assessment>> {
    groups::require_member(&state.pool, gid, cu.user.id).await?;
    validate_amount(q.amount)?;
    let item: String = q.item.trim().chars().take(80).collect();
    let today = today_in(&cu.user.timezone, (state.clock)());
    let start = u32::try_from(cu.user.period_start_day).unwrap_or(1);
    Ok(Json(
        afford::assess(&state.pool, gid, &item, q.amount, today, start).await?,
    ))
}

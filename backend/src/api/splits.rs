use axum::{
    extract::{Path, State},
    http::StatusCode,
    Json,
};

use super::extract::{ApiJson, CurrentUser};
use crate::{
    domain::{
        groups,
        splits::{self, SplitInput, SplitResult},
    },
    error::AppResult,
    state::AppState,
};

pub async fn create(
    State(state): State<AppState>,
    cu: CurrentUser,
    Path(gid): Path<i64>,
    ApiJson(input): ApiJson<SplitInput>,
) -> AppResult<(StatusCode, Json<SplitResult>)> {
    groups::require_member(&state.pool, gid, cu.user.id).await?;
    let r = splits::create(
        &state.pool,
        &state.crypto,
        gid,
        cu.user.id,
        cu.user.language,
        input,
    )
    .await?;
    if let Some(key) = r
        .transaction
        .as_ref()
        .map(|t| format!("tx:{}", t.id))
        .or_else(|| r.debts.first().map(|d| format!("debt:{}", d.id)))
    {
        let action = crate::domain::progress::Action::Record { key };
        crate::domain::progress::reward_logged(&state.pool, &cu.user, action, (state.clock)())
            .await;
    }
    Ok((StatusCode::CREATED, Json(r)))
}

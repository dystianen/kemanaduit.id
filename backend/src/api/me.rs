use axum::{extract::State, Json};
use serde::Deserialize;
use serde_json::{json, Value};
use sqlx::PgPool;

use super::extract::{ApiJson, CurrentUser};
use crate::{
    domain::{
        groups,
        users::{self, ProfilePatch, User},
    },
    error::{AppError, AppResult},
    i18n::{Lang, Msg},
    state::AppState,
};

/// Builds the `Me` JSON (see the API contract).
pub async fn build_me(pool: &PgPool, user: &User) -> AppResult<Value> {
    let groups = groups::list_for_user(pool, user.id).await?;
    Ok(json!({
        "id": user.id,
        "display_name": user.display_name,
        "telegram_username": user.telegram_username,
        "timezone": user.timezone,
        "period_start_day": user.period_start_day,
        "active_group_id": user.active_group_id,
        "language": user.language,
        "groups": groups,
    }))
}

pub async fn get_me(State(state): State<AppState>, cu: CurrentUser) -> AppResult<Json<Value>> {
    Ok(Json(build_me(&state.pool, &cu.user).await?))
}

#[derive(Deserialize)]
pub struct PatchMe {
    display_name: Option<String>,
    timezone: Option<String>,
    period_start_day: Option<i16>,
    /// `"id"` or `"en"`; anything else → 422.
    language: Option<String>,
}

pub async fn patch_me(
    State(state): State<AppState>,
    cu: CurrentUser,
    ApiJson(body): ApiJson<PatchMe>,
) -> AppResult<Json<Value>> {
    let language = body
        .language
        .map(|l| l.parse::<Lang>())
        .transpose()
        .map_err(|_| AppError::Validation(Msg::UnknownLanguage))?;
    let user = users::update_profile(
        &state.pool,
        &state.crypto,
        cu.user.id,
        ProfilePatch {
            display_name: body.display_name,
            timezone: body.timezone,
            period_start_day: body.period_start_day,
            language,
        },
    )
    .await?;
    Ok(Json(build_me(&state.pool, &user).await?))
}

#[derive(Deserialize)]
pub struct ActiveGroup {
    group_id: i64,
}

pub async fn set_active_group(
    State(state): State<AppState>,
    cu: CurrentUser,
    ApiJson(body): ApiJson<ActiveGroup>,
) -> AppResult<Json<Value>> {
    users::set_active_group(&state.pool, cu.user.id, body.group_id).await?;
    let user = users::get(&state.pool, &state.crypto, cu.user.id).await?;
    Ok(Json(build_me(&state.pool, &user).await?))
}

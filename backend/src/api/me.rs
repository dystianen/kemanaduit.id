use axum::{
    extract::State,
    response::{IntoResponse, Response},
    Json,
};
use serde::Deserialize;
use serde_json::{json, Value};
use sqlx::PgPool;

use super::extract::{ApiJson, CurrentUser};
use crate::{
    domain::{
        groups, sessions,
        users::{self, Linked, ProfilePatch, User},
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
        "telegram_linked": user.telegram_id.is_some(),
        "google_email": user.google_email,
        "timezone": user.timezone,
        "timezone_auto": user.timezone_auto,
        "period_start_day": user.period_start_day,
        "active_group_id": user.active_group_id,
        "language": user.language,
        "reminder_enabled": user.reminder_enabled,
        "reminder_hour": user.reminder_hour,
        "weekly_summary": user.weekly_summary,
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
    timezone_auto: Option<bool>,
    period_start_day: Option<i16>,
    /// `"id"` or `"en"`; anything else → 422.
    language: Option<String>,
    reminder_enabled: Option<bool>,
    reminder_hour: Option<i16>,
    weekly_summary: Option<bool>,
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
            timezone_auto: body.timezone_auto,
            period_start_day: body.period_start_day,
            language,
            reminder_enabled: body.reminder_enabled,
            reminder_hour: body.reminder_hour,
            weekly_summary: body.weekly_summary,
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

#[derive(Deserialize)]
pub struct LinkGoogle {
    credential: String,
}

/// Connects a Google account to the signed-in account. When the signed-in
/// account was blank and the Google account already had data, the session
/// moves to that account (a fresh cookie comes with the answer).
pub async fn link_google(
    State(state): State<AppState>,
    cu: CurrentUser,
    ApiJson(body): ApiJson<LinkGoogle>,
) -> AppResult<Response> {
    let verifier = state
        .google
        .as_ref()
        .ok_or(AppError::Validation(Msg::GoogleOff))?;
    let identity = verifier
        .verify(&body.credential)
        .await
        .ok_or(AppError::Validation(Msg::LoginFailed))?;
    match users::link_google(&state.pool, &state.crypto, cu.user.id, &identity).await? {
        Linked::Done(user) => Ok(Json(build_me(&state.pool, &user).await?).into_response()),
        Linked::Moved(user) => super::auth::login_response(&state, &user).await,
    }
}

/// A one-time `t.me` link that connects Telegram to the signed-in account.
pub async fn telegram_link(
    State(state): State<AppState>,
    cu: CurrentUser,
) -> AppResult<Json<Value>> {
    if state.config.bot_username.is_empty() {
        return Err(AppError::Validation(Msg::TelegramOff));
    }
    let token = sessions::create_telegram_link(&state.pool, cu.user.id).await?;
    Ok(Json(json!({
        "url": format!("https://t.me/{}?start=link_{token}", state.config.bot_username),
    })))
}

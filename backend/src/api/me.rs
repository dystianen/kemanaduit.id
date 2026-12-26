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
        groups, push_subscriptions, sessions,
        types::NotifyVia,
        users::{self, Linked, ProfilePatch, User},
    },
    error::{AppError, AppResult},
    i18n::{self, Lang, Msg},
    push::{Notification, Push, Subscription},
    state::AppState,
};

/// Builds the `Me` JSON (see the API contract).
pub async fn build_me(pool: &PgPool, user: &User) -> AppResult<Value> {
    let groups = groups::list_for_user(pool, user.id).await?;
    let onboarded = users::is_onboarded(pool, user.id).await?;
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
        "notify_via": user.notify_via,
        "onboarded": onboarded,
        "groups": groups,
    }))
}

/// `POST /me/onboarding`: the setup guide was finished or skipped.
pub async fn finish_onboarding(
    State(state): State<AppState>,
    cu: CurrentUser,
) -> AppResult<Json<Value>> {
    users::mark_onboarded(&state.pool, cu.user.id).await?;
    Ok(Json(build_me(&state.pool, &cu.user).await?))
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
    /// `"telegram"`, `"push"` or `"both"`.
    notify_via: Option<NotifyVia>,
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
            notify_via: body.notify_via,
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

#[derive(Deserialize)]
pub struct PushKeys {
    p256dh: String,
    auth: String,
}

/// `PushSubscription.toJSON()` from the browser.
#[derive(Deserialize)]
pub struct PushSubscriptionBody {
    endpoint: String,
    keys: PushKeys,
}

#[derive(Deserialize)]
pub struct PushEndpointBody {
    endpoint: String,
}

fn push_service(state: &AppState) -> AppResult<&Push> {
    state
        .push
        .as_ref()
        .ok_or(AppError::Validation(Msg::PushOff))
}

fn decode_key(v: &str, len: usize) -> AppResult<Vec<u8>> {
    use base64::{engine::general_purpose::URL_SAFE_NO_PAD, Engine};
    URL_SAFE_NO_PAD
        .decode(v.trim().trim_end_matches('='))
        .ok()
        .filter(|b| b.len() == len)
        .ok_or(AppError::Validation(Msg::PushInvalid))
}

/// Turns notifications on for this device (idempotent; the app re-sends it on start).
pub async fn push_subscribe(
    State(state): State<AppState>,
    cu: CurrentUser,
    ApiJson(body): ApiJson<PushSubscriptionBody>,
) -> AppResult<axum::http::StatusCode> {
    push_service(&state)?;
    let endpoint = body.endpoint.trim();
    if !endpoint.starts_with("https://") || endpoint.len() > 2048 {
        return Err(AppError::Validation(Msg::PushInvalid));
    }
    let sub = Subscription {
        endpoint: endpoint.to_string(),
        p256dh: decode_key(&body.keys.p256dh, 65)?,
        auth: decode_key(&body.keys.auth, 16)?,
    };
    push_subscriptions::upsert(&state.pool, cu.user.id, &sub).await?;
    Ok(axum::http::StatusCode::NO_CONTENT)
}

/// Turns notifications off for this device.
pub async fn push_unsubscribe(
    State(state): State<AppState>,
    cu: CurrentUser,
    ApiJson(body): ApiJson<PushEndpointBody>,
) -> AppResult<axum::http::StatusCode> {
    push_subscriptions::remove(&state.pool, cu.user.id, body.endpoint.trim()).await?;
    Ok(axum::http::StatusCode::NO_CONTENT)
}

/// Sends a test notification to the user's devices; `sent` is how many accepted it.
pub async fn push_test(State(state): State<AppState>, cu: CurrentUser) -> AppResult<Json<Value>> {
    let push = push_service(&state)?;
    let (title, body) = i18n::push::test(cu.user.language);
    let n = Notification {
        title,
        body,
        url: "/dashboard/settings".to_string(),
        tag: "test".to_string(),
    };
    let sent =
        push_subscriptions::send_to_user(&state.pool, push.sender.as_ref(), cu.user.id, &n).await;
    Ok(Json(json!({ "sent": sent })))
}

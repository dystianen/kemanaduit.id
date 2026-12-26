use std::collections::BTreeMap;

use axum::{
    extract::State,
    http::{header, HeaderValue, StatusCode},
    response::{IntoResponse, Response},
    Json,
};
use serde::Deserialize;
use serde_json::{json, Value};

use super::{
    extract::{cookie_value, ApiJson, SESSION_COOKIE},
    me::build_me,
};
use crate::{
    config::Config,
    domain::{
        sessions,
        users::{self, TelegramIdentity, User},
    },
    error::{AppError, AppResult},
    i18n::Msg,
    state::AppState,
    telegram::login::verify_login_widget,
};

const SESSION_MAX_AGE_SECS: u32 = 30 * 24 * 60 * 60;

fn session_cookie(config: &Config, value: &str, max_age: u32) -> AppResult<HeaderValue> {
    let secure = if config.cookie_secure { "; Secure" } else { "" };
    HeaderValue::from_str(&format!(
        "{SESSION_COOKIE}={value}; HttpOnly; SameSite=Strict; Path=/; Max-Age={max_age}{secure}"
    ))
    .map_err(|e| AppError::Internal(e.into()))
}

/// Creates a session for `user` and answers with `Me` plus the session cookie.
pub(super) async fn login_response(state: &AppState, user: &User) -> AppResult<Response> {
    let token = sessions::create(&state.pool, user.id).await?;
    let cookie = session_cookie(&state.config, &token, SESSION_MAX_AGE_SECS)?;
    let me = build_me(&state.pool, user).await?;
    Ok(([(header::SET_COOKIE, cookie)], Json(me)).into_response())
}

pub async fn config(State(state): State<AppState>) -> Json<Value> {
    Json(json!({
        "bot_username": state.config.bot_username,
        "dev_login": state.config.dev_login,
        "google_client_id": state.google.as_ref().and(state.config.google_client_id.as_deref()),
        "receipt_scan": state.receipts.is_some(),
        "vapid_public_key": state.push.as_ref().map(|p| p.public_key.as_str()),
    }))
}

fn now_unix() -> i64 {
    chrono::Utc::now().timestamp()
}

/// Flattens the widget's JSON payload into strings (numbers without quotes,
/// nulls skipped). Nested values make the payload invalid.
fn stringify_payload(obj: serde_json::Map<String, Value>) -> Option<BTreeMap<String, String>> {
    let mut map = BTreeMap::new();
    for (k, v) in obj {
        let s = match v {
            Value::Null => continue,
            Value::String(s) => s,
            Value::Number(n) => n.to_string(),
            Value::Bool(b) => b.to_string(),
            Value::Array(_) | Value::Object(_) => return None,
        };
        map.insert(k, s);
    }
    Some(map)
}

pub async fn telegram(
    State(state): State<AppState>,
    ApiJson(mut body): ApiJson<serde_json::Map<String, Value>>,
) -> AppResult<Response> {
    // `language` is ours (browser language), not part of the signed widget payload.
    let language = match body.remove("language") {
        Some(Value::String(l)) => Some(l),
        _ => None,
    };
    let fields = stringify_payload(body).ok_or(AppError::Unauthorized)?;
    if state.config.bot_token.is_empty()
        || !verify_login_widget(&fields, &state.config.bot_token, now_unix())
    {
        return Err(AppError::Unauthorized);
    }
    let id = fields
        .get("id")
        .and_then(|v| v.parse::<i64>().ok())
        .ok_or(AppError::Unauthorized)?;
    let first_name = fields
        .get("first_name")
        .filter(|n| !n.trim().is_empty())
        .cloned()
        .ok_or(AppError::Unauthorized)?;
    let identity = TelegramIdentity {
        id,
        first_name,
        last_name: fields.get("last_name").cloned(),
        username: fields.get("username").cloned(),
        language_code: language,
    };
    let (user, _) =
        users::upsert_from_telegram(&state.pool, &state.crypto, &identity.private()).await?;
    login_response(&state, &user).await
}

#[derive(Deserialize)]
pub struct GoogleBody {
    /// The ID token from Google Identity Services.
    credential: String,
    /// Browser language; only used when the account is created.
    #[serde(default)]
    language: Option<String>,
}

/// Sign in (or sign up) with Google.
pub async fn google(
    State(state): State<AppState>,
    ApiJson(body): ApiJson<GoogleBody>,
) -> AppResult<Response> {
    let verifier = state
        .google
        .as_ref()
        .ok_or(AppError::Validation(Msg::GoogleOff))?;
    let identity = verifier
        .verify(&body.credential)
        .await
        .ok_or(AppError::Unauthorized)?;
    let (user, _) = users::upsert_from_google(
        &state.pool,
        &state.crypto,
        &identity,
        body.language.as_deref(),
    )
    .await?;
    login_response(&state, &user).await
}

#[derive(Deserialize)]
pub struct MagicBody {
    token: String,
}

pub async fn magic(
    State(state): State<AppState>,
    ApiJson(body): ApiJson<MagicBody>,
) -> AppResult<Response> {
    let user_id = sessions::consume_magic_link(&state.pool, &body.token).await?;
    let user = users::get(&state.pool, &state.crypto, user_id).await?;
    login_response(&state, &user).await
}

#[derive(Deserialize)]
pub struct DevLoginBody {
    telegram_id: i64,
    name: String,
    /// Browser language (e.g. `"en-US"`); only used when the account is created.
    #[serde(default)]
    language: Option<String>,
}

pub async fn dev_login(
    State(state): State<AppState>,
    ApiJson(body): ApiJson<DevLoginBody>,
) -> AppResult<Response> {
    // Route is only registered when dev login is enabled; this is defense in depth.
    if !state.config.dev_login {
        return Err(AppError::NotFound);
    }
    let name = body.name.trim();
    if name.is_empty() {
        return Err(AppError::Validation(Msg::NameRequired));
    }
    let identity = TelegramIdentity {
        id: body.telegram_id,
        first_name: name.to_string(),
        last_name: None,
        username: None,
        language_code: body.language,
    };
    let (user, _) =
        users::upsert_from_telegram(&state.pool, &state.crypto, &identity.private()).await?;
    login_response(&state, &user).await
}

pub async fn logout(
    State(state): State<AppState>,
    headers: header::HeaderMap,
) -> AppResult<Response> {
    if let Some(token) = cookie_value(&headers, SESSION_COOKIE) {
        if let Err(e) = sessions::delete(&state.pool, &token).await {
            tracing::error!(error = ?e, "failed to delete session on logout");
        }
    }
    let cookie = session_cookie(&state.config, "", 0)?;
    Ok((StatusCode::NO_CONTENT, [(header::SET_COOKIE, cookie)]).into_response())
}

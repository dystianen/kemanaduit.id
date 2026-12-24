use axum::{
    extract::{FromRequest, FromRequestParts, Query, Request, State},
    http::{header, request::Parts, HeaderMap, Method},
    middleware::Next,
    response::Response,
};
use serde::de::DeserializeOwned;

use crate::{
    domain::{sessions, users, users::User},
    error::{AppError, AppResult, ErrorBody},
    i18n::{self, Lang, Msg},
    state::AppState,
};

pub const SESSION_COOKIE: &str = "ct_session";

/// Value of cookie `name` from the request headers, if present.
pub fn cookie_value(headers: &HeaderMap, name: &str) -> Option<String> {
    headers
        .get_all(header::COOKIE)
        .iter()
        .filter_map(|v| v.to_str().ok())
        .flat_map(|v| v.split(';'))
        .filter_map(|pair| pair.trim().split_once('='))
        .find(|(k, _)| *k == name)
        .map(|(_, v)| v.to_string())
}

/// The authenticated user, from the `ct_session` cookie. Missing or invalid → 401.
pub struct CurrentUser {
    pub user: User,
}

impl FromRequestParts<AppState> for CurrentUser {
    type Rejection = AppError;

    async fn from_request_parts(parts: &mut Parts, state: &AppState) -> AppResult<Self> {
        let token = cookie_value(&parts.headers, SESSION_COOKIE).ok_or(AppError::Unauthorized)?;
        let user_id = sessions::user_for_token(&state.pool, &token)
            .await?
            .ok_or(AppError::Unauthorized)?;
        // A session whose user vanished is treated as unauthenticated.
        let user = match users::get(&state.pool, &state.crypto, user_id).await {
            Ok(u) => u,
            Err(AppError::NotFound) => return Err(AppError::Unauthorized),
            Err(e) => return Err(e),
        };
        Ok(CurrentUser { user })
    }
}

fn is_json(headers: &HeaderMap) -> bool {
    headers
        .get(header::CONTENT_TYPE)
        .and_then(|v| v.to_str().ok())
        .and_then(|v| v.split(';').next())
        .is_some_and(|essence| essence.trim().eq_ignore_ascii_case("application/json"))
}

/// Middleware for `/api`: POST/PUT/PATCH must carry `Content-Type: application/json`
/// (also when the body is empty), otherwise 415.
pub async fn json_only(req: Request, next: Next) -> Result<Response, AppError> {
    let mutating = matches!(*req.method(), Method::POST | Method::PUT | Method::PATCH);
    if mutating && !is_json(req.headers()) {
        return Err(AppError::UnsupportedMediaType);
    }
    Ok(next.run(req).await)
}

/// Language of the requester for error messages: the signed-in user's
/// language when the session cookie is valid, else `Accept-Language`, else Indonesian.
pub async fn request_lang(state: &AppState, headers: &HeaderMap) -> Lang {
    if let Some(token) = cookie_value(headers, SESSION_COOKIE) {
        match sessions::language_for_token(&state.pool, &token).await {
            Ok(Some(lang)) => return lang,
            Ok(None) => {}
            Err(e) => tracing::warn!(error = ?e, "language lookup failed"),
        }
    }
    accept_language(headers).unwrap_or_default()
}

pub fn accept_language(headers: &HeaderMap) -> Option<Lang> {
    headers
        .get(header::ACCEPT_LANGUAGE)
        .and_then(|v| v.to_str().ok())
        .and_then(i18n::from_accept_language)
}

/// Layer for `/api`: error responses ([`AppError`]) are rendered in
/// Indonesian first; this re-renders them in the requester's language.
/// The language is only looked up when the response is an error.
pub async fn localize_errors(State(state): State<AppState>, req: Request, next: Next) -> Response {
    let headers = req.headers().clone();
    let resp = next.run(req).await;
    let Some(body) = resp.extensions().get::<ErrorBody>().cloned() else {
        return resp;
    };
    match request_lang(&state, &headers).await {
        Lang::Id => resp,
        lang => body.render(lang),
    }
}

/// JSON body extractor whose rejections use the API error format (422).
pub struct ApiJson<T>(pub T);

impl<T, S> FromRequest<S> for ApiJson<T>
where
    T: DeserializeOwned,
    S: Send + Sync,
{
    type Rejection = AppError;

    async fn from_request(req: Request, state: &S) -> AppResult<Self> {
        match axum::Json::<T>::from_request(req, state).await {
            Ok(axum::Json(v)) => Ok(ApiJson(v)),
            Err(rej) => match rej.status() {
                axum::http::StatusCode::UNSUPPORTED_MEDIA_TYPE => {
                    Err(AppError::UnsupportedMediaType)
                }
                _ => Err(AppError::Validation(Msg::InvalidBody)),
            },
        }
    }
}

/// Query-string extractor whose rejections use the API error format (422).
pub struct ApiQuery<T>(pub T);

impl<T, S> FromRequestParts<S> for ApiQuery<T>
where
    T: DeserializeOwned,
    S: Send + Sync,
{
    type Rejection = AppError;

    async fn from_request_parts(parts: &mut Parts, state: &S) -> AppResult<Self> {
        match Query::<T>::from_request_parts(parts, state).await {
            Ok(Query(v)) => Ok(ApiQuery(v)),
            Err(_) => Err(AppError::Validation(Msg::InvalidParams)),
        }
    }
}

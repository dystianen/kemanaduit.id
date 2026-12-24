use axum::{
    http::StatusCode,
    response::{IntoResponse, Response},
    Json,
};
use serde_json::json;

use crate::i18n::{Lang, Msg};

#[derive(Debug)]
pub enum AppError {
    NotFound,
    Forbidden,
    Unauthorized,
    Validation(Msg),
    UnsupportedMediaType,
    /// 429: a quota was used up.
    TooManyRequests(Msg),
    /// 503: an optional service is not configured or failed.
    Unavailable(Msg),
    Internal(anyhow::Error),
}

pub type AppResult<T> = Result<T, AppError>;

impl From<sqlx::Error> for AppError {
    fn from(e: sqlx::Error) -> Self {
        match e {
            sqlx::Error::RowNotFound => AppError::NotFound,
            other => AppError::Internal(other.into()),
        }
    }
}

impl From<anyhow::Error> for AppError {
    fn from(e: anyhow::Error) -> Self {
        AppError::Internal(e)
    }
}

/// An error response whose message has not been localized yet. Attached to
/// the response extensions by [`AppError::into_response`] so the API's
/// language layer can re-render it in the requester's language.
#[derive(Debug, Clone)]
pub struct ErrorBody {
    pub status: StatusCode,
    pub code: &'static str,
    pub message: Msg,
}

impl ErrorBody {
    /// `{error, message}` JSON with the message rendered in `lang`.
    pub fn render(&self, lang: Lang) -> Response {
        let body = json!({ "error": self.code, "message": self.message.render(lang) });
        (self.status, Json(body)).into_response()
    }
}

impl AppError {
    fn into_body(self) -> ErrorBody {
        let (status, code, message) = match self {
            AppError::NotFound => (StatusCode::NOT_FOUND, "not_found", Msg::NotFound),
            AppError::Forbidden => (StatusCode::FORBIDDEN, "forbidden", Msg::Forbidden),
            AppError::Unauthorized => (StatusCode::UNAUTHORIZED, "unauthorized", Msg::Unauthorized),
            AppError::Validation(msg) => (StatusCode::UNPROCESSABLE_ENTITY, "validation", msg),
            AppError::UnsupportedMediaType => (
                StatusCode::UNSUPPORTED_MEDIA_TYPE,
                "validation",
                Msg::UnsupportedMediaType,
            ),
            AppError::TooManyRequests(msg) => (StatusCode::TOO_MANY_REQUESTS, "rate_limited", msg),
            AppError::Unavailable(msg) => (StatusCode::SERVICE_UNAVAILABLE, "unavailable", msg),
            AppError::Internal(e) => {
                tracing::error!(error = ?e, "internal error");
                (StatusCode::INTERNAL_SERVER_ERROR, "internal", Msg::Internal)
            }
        };
        ErrorBody {
            status,
            code,
            message,
        }
    }
}

/// Renders in Indonesian (the default); under `/api` the language layer
/// re-renders it for the requester (see `api::extract::localize_errors`).
impl IntoResponse for AppError {
    fn into_response(self) -> Response {
        let body = self.into_body();
        let mut resp = body.render(Lang::Id);
        resp.extensions_mut().insert(body);
        resp
    }
}

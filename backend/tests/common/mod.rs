#![allow(dead_code)]

use std::sync::Arc;

use axum::{
    body::Body,
    http::{header, HeaderMap, Method, Request, StatusCode},
    Router,
};
use cash_tracker::{
    build_app,
    config::Config,
    domain::{
        sessions,
        users::{self, TelegramIdentity, User},
    },
    state::AppState,
    telegram::client::RecordingBotApi,
};
use http_body_util::BodyExt;
use serde_json::Value;
use sqlx::PgPool;
use tower::ServiceExt;

pub struct TestApp {
    pub router: Router,
    pub pool: PgPool,
    pub bot: Arc<RecordingBotApi>,
}

impl TestApp {
    pub fn new(pool: PgPool) -> TestApp {
        Self::with_config(pool, Config::for_tests("postgres://unused"))
    }

    pub fn with_config(pool: PgPool, config: Config) -> TestApp {
        let bot = Arc::new(RecordingBotApi::default());
        let state = AppState {
            pool: pool.clone(),
            config: Arc::new(config),
            bot: bot.clone(),
        };
        TestApp {
            router: build_app(state),
            pool,
            bot,
        }
    }

    /// Sends a request; returns status and the body parsed as JSON.
    /// Non-JSON bodies are returned as `Value::String`.
    /// Mutating methods always carry `Content-Type: application/json`
    /// (like the frontend), even without a body.
    pub async fn request(
        &self,
        method: Method,
        path: &str,
        body: Option<Value>,
        cookie: Option<&str>,
    ) -> (StatusCode, Value) {
        let (status, _, value) = self.request_full(method, path, body, cookie).await;
        (status, value)
    }

    /// Same as `request`, but also returns the response headers.
    pub async fn request_full(
        &self,
        method: Method,
        path: &str,
        body: Option<Value>,
        cookie: Option<&str>,
    ) -> (StatusCode, HeaderMap, Value) {
        let mutating = matches!(method, Method::POST | Method::PUT | Method::PATCH);
        let content_type = (body.is_some() || mutating).then_some("application/json");
        let bytes = body.map(|v| v.to_string()).unwrap_or_default();
        self.request_raw(method, path, bytes, content_type, cookie)
            .await
    }

    /// Sends exact bytes with an arbitrary (or missing) content type.
    pub async fn request_raw(
        &self,
        method: Method,
        path: &str,
        body: impl Into<String>,
        content_type: Option<&str>,
        cookie: Option<&str>,
    ) -> (StatusCode, HeaderMap, Value) {
        let mut builder = Request::builder().method(method).uri(path);
        if let Some(c) = cookie {
            builder = builder.header(header::COOKIE, c);
        }
        if let Some(ct) = content_type {
            builder = builder.header(header::CONTENT_TYPE, ct);
        }
        let req = builder
            .body(Body::from(body.into()))
            .expect("build request");
        let resp = self
            .router
            .clone()
            .oneshot(req)
            .await
            .expect("router is infallible");
        let status = resp.status();
        let headers = resp.headers().clone();
        let bytes = resp
            .into_body()
            .collect()
            .await
            .expect("read body")
            .to_bytes();
        let value = serde_json::from_slice(&bytes)
            .unwrap_or_else(|_| Value::String(String::from_utf8_lossy(&bytes).into_owned()));
        (status, headers, value)
    }

    /// Creates (or finds) a user and a session. Returns the user and the
    /// `Cookie` header value `ct_session=<token>`.
    pub async fn login(&self, telegram_id: i64, name: &str) -> (User, String) {
        let identity = TelegramIdentity {
            id: telegram_id,
            first_name: name.to_string(),
            last_name: None,
            username: Some(format!("{}_tg", name.to_lowercase())),
        };
        let (user, _) = users::upsert_from_telegram(&self.pool, &identity)
            .await
            .expect("upsert user");
        let token = sessions::create(&self.pool, user.id)
            .await
            .expect("create session");
        (user, format!("ct_session={token}"))
    }
}

#![allow(dead_code)]

use std::sync::{Arc, Mutex};

use axum::{
    body::Body,
    http::{header, HeaderMap, Method, Request, StatusCode},
    Router,
};
use cash_tracker::{
    build_app,
    config::Config,
    crypto::Crypto,
    domain::{
        identity_migration, sessions,
        users::{self, TelegramIdentity, User},
    },
    state::AppState,
    telegram::client::RecordingBotApi,
};
use chrono::{DateTime, Utc};
use http_body_util::BodyExt;
use serde_json::{json, Value};
use sqlx::PgPool;
use tower::ServiceExt;

pub struct TestApp {
    pub router: Router,
    pub pool: PgPool,
    pub bot: Arc<RecordingBotApi>,
    pub push: Arc<cash_tracker::push::RecordingPushSender>,
    pub state: AppState,
    now: Arc<Mutex<DateTime<Utc>>>,
}

impl TestApp {
    pub async fn new(pool: PgPool) -> TestApp {
        Self::with_config(pool, Config::for_tests("postgres://unused")).await
    }

    /// Also brings the schema to its production shape (see [`identity_schema`]).
    pub async fn with_config(pool: PgPool, config: Config) -> TestApp {
        let reader: Arc<dyn cash_tracker::ai::ReceiptReader> =
            Arc::new(cash_tracker::ai::FakeReceiptReader(Some(fake_receipt())));
        Self::build(pool, config, Some(reader)).await
    }

    /// Receipt scanning with the given reader (`None` = not configured).
    pub async fn with_reader(
        pool: PgPool,
        reader: Option<Arc<dyn cash_tracker::ai::ReceiptReader>>,
    ) -> TestApp {
        Self::build(pool, Config::for_tests("postgres://unused"), reader).await
    }

    async fn build(
        pool: PgPool,
        config: Config,
        reader: Option<Arc<dyn cash_tracker::ai::ReceiptReader>>,
    ) -> TestApp {
        identity_schema(&pool).await;
        let bot = Arc::new(RecordingBotApi::default());
        let push = Arc::new(cash_tracker::push::RecordingPushSender::default());
        let now = Arc::new(Mutex::new(Utc::now()));
        let clock_now = now.clone();
        let crypto = Arc::new(Crypto::new(
            &config.data_encryption_key,
            &config.data_index_key,
        ));
        let state = AppState {
            pool: pool.clone(),
            config: Arc::new(config),
            crypto,
            bot: bot.clone(),
            receipts: reader,
            google: Some(Arc::new(cash_tracker::google::FakeGoogleVerifier)),
            push: Some(cash_tracker::push::Push {
                sender: push.clone(),
                public_key: "test-vapid-public-key".to_string(),
            }),
            clock: Arc::new(move || *clock_now.lock().unwrap_or_else(|e| e.into_inner())),
        };
        TestApp {
            router: build_app(state.clone()),
            state,
            pool,
            bot,
            push,
            now,
        }
    }

    /// Fixes the bot clock at `t`.
    pub fn set_now(&self, t: DateTime<Utc>) {
        *self.now.lock().unwrap_or_else(|e| e.into_inner()) = t;
    }

    /// Posts a Telegram update to the webhook with the configured secret.
    pub async fn send_update(&self, v: Value) -> StatusCode {
        let req = Request::builder()
            .method(Method::POST)
            .uri("/telegram/webhook")
            .header(header::CONTENT_TYPE, "application/json")
            .header("X-Telegram-Bot-Api-Secret-Token", "test-secret")
            .body(Body::from(v.to_string()))
            .expect("build request");
        let status = self
            .router
            .clone()
            .oneshot(req)
            .await
            .expect("router is infallible")
            .status();
        assert_eq!(status, StatusCode::OK, "webhook must answer 200");
        status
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

    /// GET returning the raw body bytes (for binary downloads).
    pub async fn get_bytes(&self, path: &str, cookie: &str) -> (StatusCode, HeaderMap, Vec<u8>) {
        let req = Request::builder()
            .method(Method::GET)
            .uri(path)
            .header(header::COOKIE, cookie)
            .body(Body::empty())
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
            .to_bytes()
            .to_vec();
        (status, headers, bytes)
    }

    /// Creates (or finds) a user and a session. Returns the user and the
    /// `Cookie` header value `ct_session=<token>`.
    pub async fn login(&self, telegram_id: i64, name: &str) -> (User, String) {
        let identity = TelegramIdentity {
            id: telegram_id,
            first_name: name.to_string(),
            last_name: None,
            username: Some(format!("{}_tg", name.to_lowercase())),
            language_code: None,
        };
        let (user, _) = users::upsert_from_telegram(
            &self.pool,
            &cash_tracker::crypto::Crypto::for_tests(),
            &identity,
        )
        .await
        .expect("upsert user");
        let token = sessions::create(&self.pool, user.id)
            .await
            .expect("create session");
        (user, format!("ct_session={token}"))
    }
}

/// `#[sqlx::test]` applies only the SQL migrations; run the startup identity
/// migration too so tests use the production schema (plaintext columns
/// dropped). A no-op when already applied.
pub async fn identity_schema(pool: &PgPool) {
    identity_migration::run(pool, &Crypto::for_tests())
        .await
        .expect("identity migration");
}

/// A text message without a `date` (0), so the bot falls back to its clock.
pub fn tg_text(update_id: i64, tg_user_id: i64, text: &str) -> Value {
    tg_text_dated(update_id, tg_user_id, text, 0)
}

/// A text message sent at `at` (Telegram `message.date`, unix seconds).
pub fn tg_text_at(update_id: i64, tg_user_id: i64, text: &str, at: DateTime<Utc>) -> Value {
    tg_text_dated(update_id, tg_user_id, text, at.timestamp())
}

fn tg_text_dated(update_id: i64, tg_user_id: i64, text: &str, date: i64) -> Value {
    json!({
        "update_id": update_id,
        "message": {
            "message_id": update_id,
            "from": {"id": tg_user_id, "first_name": "Tester"},
            "chat": {"id": tg_user_id, "type": "private"},
            "text": text,
            "date": date
        }
    })
}

pub fn tg_callback(update_id: i64, tg_user_id: i64, data: &str, message_id: i64) -> Value {
    json!({
        "update_id": update_id,
        "callback_query": {
            "id": format!("cb{update_id}"),
            "from": {"id": tg_user_id, "first_name": "Tester"},
            "message": {
                "message_id": message_id,
                "from": {"id": 1, "first_name": "Bot"},
                "chat": {"id": tg_user_id, "type": "private"},
                "text": "x",
                "date": 1_800_000_000
            },
            "data": data
        }
    })
}

/// What the fake receipt reader returns in tests.
pub fn fake_receipt() -> cash_tracker::ai::ReceiptDraft {
    cash_tracker::ai::ReceiptDraft {
        is_receipt: true,
        merchant: Some("Indomaret Fatmawati".into()),
        total: Some(48_500),
        date: chrono::NaiveDate::from_ymd_opt(2026, 12, 23),
        category: Some("Belanja".into()),
    }
}

/// A photo message (two sizes; the bot must pick the last, largest one).
pub fn tg_photo(update_id: i64, tg_user_id: i64, caption: Option<&str>) -> Value {
    json!({
        "update_id": update_id,
        "message": {
            "message_id": update_id,
            "from": {"id": tg_user_id, "first_name": "Tester"},
            "chat": {"id": tg_user_id, "type": "private"},
            "photo": [
                {"file_id": "small", "width": 90, "height": 160, "file_size": 2000},
                {"file_id": "large", "width": 720, "height": 1280, "file_size": 90000}
            ],
            "caption": caption,
            "date": 0
        }
    })
}

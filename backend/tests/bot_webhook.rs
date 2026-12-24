mod common;

use axum::http::{header, Method, Request, StatusCode};
use common::TestApp;
use serde_json::{json, Value};
use sqlx::PgPool;
use tower::ServiceExt;

const SECRET: &str = "test-secret";

async fn post(app: &TestApp, secret: Option<&str>, body: &str) -> StatusCode {
    let mut b = Request::builder()
        .method(Method::POST)
        .uri("/telegram/webhook")
        .header(header::CONTENT_TYPE, "application/json");
    if let Some(s) = secret {
        b = b.header("X-Telegram-Bot-Api-Secret-Token", s);
    }
    let req = b.body(axum::body::Body::from(body.to_string())).unwrap();
    app.router.clone().oneshot(req).await.unwrap().status()
}

fn start_update(update_id: i64, chat_type: &str) -> Value {
    json!({
        "update_id": update_id,
        "message": {
            "message_id": 1,
            "from": {"id": 555, "first_name": "Budi"},
            "chat": {"id": 555, "type": chat_type},
            "text": "/start",
            "date": 1_800_000_000
        }
    })
}

async fn update_rows(pool: &PgPool) -> i64 {
    sqlx::query_scalar("SELECT count(*) FROM tg_updates")
        .fetch_one(pool)
        .await
        .unwrap()
}

#[sqlx::test(migrations = "./migrations")]
async fn webhook_rejects_bad_secret_401(pool: PgPool) {
    let app = TestApp::new(pool.clone()).await;
    let body = start_update(1, "private").to_string();
    assert_eq!(post(&app, None, &body).await, StatusCode::UNAUTHORIZED);
    assert_eq!(
        post(&app, Some("wrong"), &body).await,
        StatusCode::UNAUTHORIZED
    );
    assert_eq!(update_rows(&pool).await, 0);
}

#[sqlx::test(migrations = "./migrations")]
async fn garbage_body_with_good_secret_is_200(pool: PgPool) {
    let app = TestApp::new(pool.clone()).await;
    assert_eq!(post(&app, Some(SECRET), "not json").await, StatusCode::OK);
    assert_eq!(update_rows(&pool).await, 0);
}

#[sqlx::test(migrations = "./migrations")]
async fn duplicate_update_recorded_once(pool: PgPool) {
    let app = TestApp::new(pool.clone()).await;
    let body = start_update(7, "private").to_string();
    assert_eq!(post(&app, Some(SECRET), &body).await, StatusCode::OK);
    assert_eq!(post(&app, Some(SECRET), &body).await, StatusCode::OK);
    assert_eq!(update_rows(&pool).await, 1);
}

#[sqlx::test(migrations = "./migrations")]
async fn duplicate_update_processed_once(pool: PgPool) {
    let app = TestApp::new(pool.clone()).await;
    let body = start_update(8, "private").to_string();
    assert_eq!(post(&app, Some(SECRET), &body).await, StatusCode::OK);
    assert_eq!(post(&app, Some(SECRET), &body).await, StatusCode::OK);
    assert_eq!(app.bot.take().len(), 1);
    let users: i64 = sqlx::query_scalar("SELECT count(*) FROM users")
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(users, 1);
}

#[sqlx::test(migrations = "./migrations")]
async fn group_chat_ignored(pool: PgPool) {
    let app = TestApp::new(pool.clone()).await;
    let body = start_update(9, "group").to_string();
    assert_eq!(post(&app, Some(SECRET), &body).await, StatusCode::OK);
    assert!(app.bot.take().is_empty());
}

#[sqlx::test(migrations = "./migrations")]
async fn dedup_insert_failure_is_500_so_telegram_retries(pool: PgPool) {
    let app = TestApp::new(pool.clone()).await;
    sqlx::query("DROP TABLE tg_updates")
        .execute(&pool)
        .await
        .unwrap();
    let body = start_update(10, "private").to_string();
    assert_eq!(
        post(&app, Some(SECRET), &body).await,
        StatusCode::INTERNAL_SERVER_ERROR
    );
    assert!(app.bot.take().is_empty());
}

#[sqlx::test(migrations = "./migrations")]
async fn processing_error_after_dedup_is_200(pool: PgPool) {
    let app = TestApp::new(pool.clone()).await;
    // Breaks the handler (user upsert) but not the dedup insert.
    sqlx::query("DROP TABLE group_members, groups, users CASCADE")
        .execute(&pool)
        .await
        .unwrap();
    let body = start_update(11, "private").to_string();
    assert_eq!(post(&app, Some(SECRET), &body).await, StatusCode::OK);
    assert_eq!(update_rows(&pool).await, 1);
}

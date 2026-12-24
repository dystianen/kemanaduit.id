mod common;

use axum::http::{Method, StatusCode};
use base64::{engine::general_purpose::STANDARD, Engine};
use common::TestApp;
use serde_json::json;
use sqlx::PgPool;

async fn tx_count(pool: &PgPool) -> i64 {
    sqlx::query_scalar("SELECT count(*) FROM transactions")
        .fetch_one(pool)
        .await
        .unwrap()
}

#[sqlx::test(migrations = "./migrations")]
async fn prepare_flags_duplicates_and_guesses_categories(pool: PgPool) {
    let app = TestApp::new(pool.clone()).await;
    let (user, cookie) = app.login(91, "Ani").await;
    let gid = user.active_group_id;
    // Already recorded by hand.
    app.request(
        Method::POST,
        &format!("/api/groups/{gid}/transactions"),
        Some(json!({"kind": "expense", "amount": 25000, "note": "kopi", "occurred_on": "2026-12-20"})),
        Some(&cookie),
    )
    .await;

    let (status, body) = app
        .request(
            Method::POST,
            &format!("/api/groups/{gid}/import/prepare"),
            Some(json!({"rows": [
                {"date": "2026-12-20", "description": "QRIS 2012/ABC/123456 KOPI KENANGAN", "amount": -25000},
                {"date": "2026-12-20", "description": "QRIS KOPI LAGI", "amount": -25000},
                {"date": "2026-12-21", "description": "TRSF CR GAJI", "amount": 8000000},
                {"date": "2026-12-21", "description": "nol", "amount": 0}
            ]})),
            Some(&cookie),
        )
        .await;
    assert_eq!(status, StatusCode::OK, "{body}");
    let rows = body["rows"].as_array().unwrap();
    assert_eq!(rows.len(), 3);
    assert_eq!(rows[0]["note"], "QRIS KOPI KENANGAN");
    assert_eq!(rows[0]["kind"], "expense");
    assert_eq!(rows[0]["duplicate"], true);
    assert!(rows[0]["category_id"].is_i64(), "{}", rows[0]);
    // Only one existing match: the second identical row is new.
    assert_eq!(rows[1]["duplicate"], false);
    assert_eq!(rows[2]["kind"], "income");
    assert_eq!(rows[2]["amount"], 8000000);
    assert!(rows[2]["category_id"].is_i64(), "{}", rows[2]);
}

#[sqlx::test(migrations = "./migrations")]
async fn commit_saves_all_or_nothing(pool: PgPool) {
    let app = TestApp::new(pool.clone()).await;
    let (user, cookie) = app.login(92, "Ani").await;
    let gid = user.active_group_id;
    let url = format!("/api/groups/{gid}/import");

    let (status, _) = app
        .request(
            Method::POST,
            &url,
            Some(json!({"items": [
                {"occurred_on": "2026-12-20", "note": "a", "amount": 1000, "kind": "expense"},
                {"occurred_on": "2026-12-20", "note": "b", "amount": 1000, "kind": "expense", "category_id": 999999}
            ]})),
            Some(&cookie),
        )
        .await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(tx_count(&pool).await, 0);

    let (status, body) = app
        .request(
            Method::POST,
            &url,
            Some(json!({"items": [
                {"occurred_on": "2026-12-20", "note": "a", "amount": 1000, "kind": "expense"},
                {"occurred_on": "2026-12-21", "note": "gaji", "amount": 5000000, "kind": "income"}
            ]})),
            Some(&cookie),
        )
        .await;
    assert_eq!(status, StatusCode::CREATED, "{body}");
    assert_eq!(body["created"], 2);
    assert_eq!(tx_count(&pool).await, 2);

    let (_, other) = app.login(93, "Budi").await;
    let (status, _) = app
        .request(Method::POST, &url, Some(json!({"items": []})), Some(&other))
        .await;
    assert_eq!(status, StatusCode::NOT_FOUND);
}

#[sqlx::test(migrations = "./migrations")]
async fn scan_reads_a_statement(pool: PgPool) {
    let app = TestApp::new(pool.clone()).await;
    let (user, cookie) = app.login(94, "Ani").await;
    let gid = user.active_group_id;
    let url = format!("/api/groups/{gid}/import/scan");
    let (status, body) = app
        .request(
            Method::POST,
            &url,
            Some(json!({"file": STANDARD.encode(b"%PDF-1.4 fake"), "mime": "application/pdf"})),
            Some(&cookie),
        )
        .await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!(body["rows"].as_array().unwrap().len(), 2);
    assert_eq!(body["rows"][1]["kind"], "income");

    let (status, _) = app
        .request(
            Method::POST,
            &url,
            Some(json!({"file": STANDARD.encode(b"x"), "mime": "text/plain"})),
            Some(&cookie),
        )
        .await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(tx_count(&pool).await, 0);
}

mod common;

use axum::http::{Method, StatusCode};
use common::TestApp;
use serde_json::{json, Value};
use sqlx::PgPool;

async fn parse(app: &TestApp, gid: i64, cookie: &str, text: &str) -> (StatusCode, Value) {
    app.request(
        Method::POST,
        &format!("/api/groups/{gid}/quick/parse"),
        Some(json!({ "text": text })),
        Some(cookie),
    )
    .await
}

async fn category_id(app: &TestApp, gid: i64, cookie: &str, name: &str) -> i64 {
    let (_, body) = app
        .request(
            Method::GET,
            &format!("/api/groups/{gid}/categories"),
            None,
            Some(cookie),
        )
        .await;
    body.as_array()
        .unwrap()
        .iter()
        .find(|c| c["name"] == name)
        .unwrap()["id"]
        .as_i64()
        .unwrap()
}

#[sqlx::test(migrations = "./migrations")]
async fn parses_like_the_bot_and_saves_nothing(pool: PgPool) {
    let app = TestApp::new(pool.clone()).await;
    let (user, cookie) = app.login(1, "Anto").await;
    let gid = user.active_group_id;
    let makan = category_id(&app, gid, &cookie, "Makanan & Minuman").await;

    let (status, body) = parse(&app, gid, &cookie, "kopi 18rb, +freelance 400k\nhalo").await;
    assert_eq!(status, StatusCode::OK);
    let items = body["items"].as_array().unwrap();
    assert_eq!(items.len(), 2);
    assert_eq!(items[0]["kind"], "expense");
    assert_eq!(items[0]["amount"], 18_000);
    assert_eq!(items[0]["note"], "Kopi");
    assert_eq!(items[0]["category_id"], makan);
    assert_eq!(items[0]["keyword"], Value::Null);
    assert_eq!(items[1]["kind"], "income");
    assert_eq!(items[1]["amount"], 400_000);
    assert_eq!(body["skipped"], json!(["halo"]));

    let (n,): (i64,) = sqlx::query_as("SELECT count(*) FROM transactions")
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(n, 0);
}

#[sqlx::test(migrations = "./migrations")]
async fn unknown_word_is_offered_and_can_be_remembered(pool: PgPool) {
    let app = TestApp::new(pool).await;
    let (user, cookie) = app.login(1, "Anto").await;
    let gid = user.active_group_id;

    let (_, body) = parse(&app, gid, &cookie, "zumba 50rb").await;
    let item = &body["items"][0];
    assert_eq!(item["category_id"], Value::Null);
    assert_eq!(item["keyword"], "zumba");

    let hiburan = category_id(&app, gid, &cookie, "Hiburan").await;
    let (status, _) = app
        .request(
            Method::POST,
            &format!("/api/groups/{gid}/categories/{hiburan}/keywords"),
            Some(json!({ "keyword": "Zumba" })),
            Some(&cookie),
        )
        .await;
    assert_eq!(status, StatusCode::NO_CONTENT);

    let (_, body) = parse(&app, gid, &cookie, "zumba 50rb").await;
    assert_eq!(body["items"][0]["category_id"], hiburan);
}

#[sqlx::test(migrations = "./migrations")]
async fn other_groups_are_off_limits(pool: PgPool) {
    let app = TestApp::new(pool).await;
    let (owner, _) = app.login(1, "Anto").await;
    let (_, stranger) = app.login(2, "Budi").await;
    let gid = owner.active_group_id;

    let (status, _) = parse(&app, gid, &stranger, "kopi 18rb").await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    let (status, _) = app
        .request(
            Method::POST,
            &format!("/api/groups/{gid}/categories/1/keywords"),
            Some(json!({ "keyword": "x" })),
            Some(&stranger),
        )
        .await;
    assert_eq!(status, StatusCode::NOT_FOUND);
}

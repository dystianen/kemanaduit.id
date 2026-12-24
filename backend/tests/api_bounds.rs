mod common;

use axum::http::{Method, StatusCode};
use common::TestApp;
use serde_json::{json, Value};
use sqlx::PgPool;

async fn post(app: &TestApp, path: &str, cookie: &str, body: Value) -> (StatusCode, Value) {
    app.request(Method::POST, path, Some(body), Some(cookie))
        .await
}

fn assert_422(res: (StatusCode, Value), message: &str) {
    assert_eq!(res.0, StatusCode::UNPROCESSABLE_ENTITY, "{}", res.1);
    assert_eq!(res.1["message"], message);
}

async fn category_of_kind(pool: &PgPool, gid: i64, kind: &str) -> i64 {
    sqlx::query_scalar("SELECT id FROM categories WHERE group_id = $1 AND kind = $2 LIMIT 1")
        .bind(gid)
        .bind(kind)
        .fetch_one(pool)
        .await
        .unwrap()
}

#[sqlx::test(migrations = "./migrations")]
async fn category_kind_locked_once_used(pool: PgPool) {
    let app = TestApp::new(pool.clone()).await;
    let (user, cookie) = app.login(1, "Anto").await;
    let gid = user.active_group_id;
    let (st, cat) = post(
        &app,
        &format!("/api/groups/{gid}/categories"),
        &cookie,
        json!({"name": "Hobi", "kind": "expense"}),
    )
    .await;
    assert_eq!(st, StatusCode::CREATED);
    let id = cat["id"].as_i64().unwrap();
    let path = format!("/api/groups/{gid}/categories/{id}");

    // Unused: the kind may still change.
    let (st, _) = app
        .request(
            Method::PATCH,
            &path,
            Some(json!({"name": "Hobi", "kind": "income"})),
            Some(&cookie),
        )
        .await;
    assert_eq!(st, StatusCode::OK);

    let (st, _) = post(
        &app,
        &format!("/api/groups/{gid}/transactions"),
        &cookie,
        json!({"kind": "income", "amount": 1000, "category_id": id}),
    )
    .await;
    assert_eq!(st, StatusCode::CREATED);

    let res = app
        .request(
            Method::PATCH,
            &path,
            Some(json!({"name": "Hobi", "kind": "expense"})),
            Some(&cookie),
        )
        .await;
    assert_422(
        res,
        "Jenis kategori tidak bisa diubah karena sudah dipakai transaksi.",
    );
    // Same kind with a new name is fine.
    let (st, body) = app
        .request(
            Method::PATCH,
            &path,
            Some(json!({"name": "Hobi Baru", "kind": "income"})),
            Some(&cookie),
        )
        .await;
    assert_eq!(st, StatusCode::OK);
    assert_eq!(body["name"], "Hobi Baru");
}

#[sqlx::test(migrations = "./migrations")]
async fn transaction_amount_upper_bound(pool: PgPool) {
    let app = TestApp::new(pool.clone()).await;
    let (user, cookie) = app.login(1, "Anto").await;
    let gid = user.active_group_id;
    let cat = category_of_kind(&pool, gid, "expense").await;
    let path = format!("/api/groups/{gid}/transactions");
    let (st, tx) = post(
        &app,
        &path,
        &cookie,
        json!({"kind": "expense", "amount": 1_000_000_000_000_i64, "category_id": cat}),
    )
    .await;
    assert_eq!(st, StatusCode::CREATED);
    let res = post(
        &app,
        &path,
        &cookie,
        json!({"kind": "expense", "amount": 1_000_000_000_001_i64, "category_id": cat}),
    )
    .await;
    assert_422(res, "Jumlah maksimal Rp1.000.000.000.000.");
    let id = tx["id"].as_i64().unwrap();
    let res = app
        .request(
            Method::PATCH,
            &format!("{path}/{id}"),
            Some(json!({"amount": i64::MAX})),
            Some(&cookie),
        )
        .await;
    assert_422(res, "Jumlah maksimal Rp1.000.000.000.000.");
}

#[sqlx::test(migrations = "./migrations")]
async fn wallet_initial_balance_bound(pool: PgPool) {
    let app = TestApp::new(pool.clone()).await;
    let (user, cookie) = app.login(1, "Anto").await;
    let gid = user.active_group_id;
    let path = format!("/api/groups/{gid}/wallets");
    let (st, _) = post(
        &app,
        &path,
        &cookie,
        json!({"name": "Utang", "kind": "other", "initial_balance": -10_000_000_000_000_i64}),
    )
    .await;
    assert_eq!(st, StatusCode::CREATED);
    for bad in [10_000_000_000_001_i64, i64::MIN] {
        let res = post(
            &app,
            &path,
            &cookie,
            json!({"name": "Besar", "kind": "bank", "initial_balance": bad}),
        )
        .await;
        assert_422(res, "Saldo awal terlalu besar.");
    }
}

#[sqlx::test(migrations = "./migrations")]
async fn overview_total_does_not_overflow(pool: PgPool) {
    let app = TestApp::new(pool.clone()).await;
    let (user, cookie) = app.login(1, "Anto").await;
    let gid = user.active_group_id;
    // Rows written directly (e.g. legacy data) beyond the API bounds.
    sqlx::query(
        "INSERT INTO wallets (group_id, name, kind, initial_balance) VALUES \
         ($1, 'A', 'bank', 9223372036854775000), ($1, 'B', 'bank', 9223372036854775000)",
    )
    .bind(gid)
    .execute(&pool)
    .await
    .unwrap();
    let (st, body) = app
        .request(
            Method::GET,
            &format!("/api/groups/{gid}/reports/overview?from=2026-12-01&to=2026-12-31"),
            None,
            Some(&cookie),
        )
        .await;
    assert_eq!(st, StatusCode::OK, "{body}");
    assert_eq!(body["total_balance"], i64::MAX);
}

#[sqlx::test(migrations = "./migrations")]
async fn category_length_caps(pool: PgPool) {
    let app = TestApp::new(pool.clone()).await;
    let (user, cookie) = app.login(1, "Anto").await;
    let path = format!("/api/groups/{}/categories", user.active_group_id);
    let ok_name = "é".repeat(50);
    let (st, _) = post(
        &app,
        &path,
        &cookie,
        json!({"name": ok_name, "kind": "expense", "icon": "🏳️‍🌈", "keywords": ["k".repeat(40)]}),
    )
    .await;
    assert_eq!(st, StatusCode::CREATED);
    let cases = [
        (
            json!({"name": "a".repeat(51), "kind": "expense"}),
            "Nama kategori maksimal 50 karakter.",
        ),
        (
            json!({"name": "Ikon", "kind": "expense", "icon": "x".repeat(17)}),
            "Ikon terlalu panjang.",
        ),
        (
            json!({"name": "Kw", "kind": "expense", "keywords": ["k".repeat(41)]}),
            "Keyword maksimal 40 karakter.",
        ),
    ];
    for (body, msg) in cases {
        assert_422(post(&app, &path, &cookie, body).await, msg);
    }
}

#[sqlx::test(migrations = "./migrations")]
async fn wallet_length_caps(pool: PgPool) {
    let app = TestApp::new(pool.clone()).await;
    let (user, cookie) = app.login(1, "Anto").await;
    let path = format!("/api/groups/{}/wallets", user.active_group_id);
    let (st, _) = post(
        &app,
        &path,
        &cookie,
        json!({"name": "é".repeat(50), "kind": "bank", "aliases": ["a".repeat(40)]}),
    )
    .await;
    assert_eq!(st, StatusCode::CREATED);
    assert_422(
        post(
            &app,
            &path,
            &cookie,
            json!({"name": "a".repeat(51), "kind": "bank"}),
        )
        .await,
        "Nama kantong maksimal 50 karakter.",
    );
    assert_422(
        post(
            &app,
            &path,
            &cookie,
            json!({"name": "Al", "kind": "bank", "aliases": ["a".repeat(41)]}),
        )
        .await,
        "Alias maksimal 40 karakter.",
    );
}

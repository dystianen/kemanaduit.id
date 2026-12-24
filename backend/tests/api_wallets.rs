mod common;

use axum::http::{Method, StatusCode};
use cash_tracker::domain::groups;
use common::TestApp;
use serde_json::{json, Value};
use sqlx::PgPool;

fn wallets_path(gid: i64) -> String {
    format!("/api/groups/{gid}/wallets")
}

async fn create(app: &TestApp, gid: i64, cookie: &str, body: Value) -> (StatusCode, Value) {
    app.request(Method::POST, &wallets_path(gid), Some(body), Some(cookie))
        .await
}

async fn insert_tx(
    pool: &PgPool,
    gid: i64,
    wallet_id: i64,
    user_id: i64,
    kind: &str,
    amount: i64,
    short_id: &str,
) {
    sqlx::query(
        "INSERT INTO transactions (short_id, group_id, kind, amount, wallet_id, occurred_on, source, created_by) \
         VALUES ($1, $2, $3, $4, $5, CURRENT_DATE, 'web', $6)",
    )
    .bind(short_id)
    .bind(gid)
    .bind(kind)
    .bind(amount)
    .bind(wallet_id)
    .bind(user_id)
    .execute(pool)
    .await
    .unwrap();
}

#[sqlx::test(migrations = "./migrations")]
async fn list_seeded_wallet(pool: PgPool) {
    let app = TestApp::new(pool).await;
    let (user, cookie) = app.login(1, "Anto").await;
    let (status, body) = app
        .request(
            Method::GET,
            &wallets_path(user.active_group_id),
            None,
            Some(&cookie),
        )
        .await;
    assert_eq!(status, StatusCode::OK);
    let list = body.as_array().unwrap();
    assert_eq!(list.len(), 1);
    assert_eq!(list[0]["name"], "Tunai");
    assert_eq!(list[0]["kind"], "cash");
    assert_eq!(list[0]["balance"], 0);
    assert_eq!(list[0]["is_default"], true);
    assert!(list[0].get("group_id").is_none());
}

#[sqlx::test(migrations = "./migrations")]
async fn create_and_set_default_moves_flag(pool: PgPool) {
    let app = TestApp::new(pool).await;
    let (user, cookie) = app.login(1, "Anto").await;
    let gid = user.active_group_id;
    let (status, bca) = create(
        &app,
        gid,
        &cookie,
        json!({"name": "  BCA ", "kind": "bank", "is_default": true, "aliases": [" BCA ", "bca", "Mbanking"]}),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED);
    assert_eq!(bca["name"], "BCA");
    assert_eq!(bca["aliases"], json!(["bca", "mbanking"]));
    assert_eq!(bca["initial_balance"], 0);
    assert_eq!(bca["is_default"], true);

    let (_, body) = app
        .request(Method::GET, &wallets_path(gid), None, Some(&cookie))
        .await;
    let defaults: Vec<&Value> = body
        .as_array()
        .unwrap()
        .iter()
        .filter(|w| w["is_default"] == true)
        .collect();
    assert_eq!(defaults.len(), 1);
    assert_eq!(defaults[0]["name"], "BCA");
    // default first
    assert_eq!(body[0]["name"], "BCA");
}

#[sqlx::test(migrations = "./migrations")]
async fn validation_errors(pool: PgPool) {
    let app = TestApp::new(pool).await;
    let (user, cookie) = app.login(1, "Anto").await;
    let gid = user.active_group_id;
    let (status, body) = create(&app, gid, &cookie, json!({"name": "  ", "kind": "bank"})).await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(body["message"], "Nama kantong wajib diisi.");
    let (status, body) = create(&app, gid, &cookie, json!({"name": "tunai", "kind": "bank"})).await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(body["message"], "Nama kantong sudah dipakai.");
    let (status, _) = create(&app, gid, &cookie, json!({"name": "X", "kind": "bogus"})).await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
}

#[sqlx::test(migrations = "./migrations")]
async fn balance_includes_transactions(pool: PgPool) {
    let app = TestApp::new(pool.clone()).await;
    let (user, cookie) = app.login(1, "Anto").await;
    let gid = user.active_group_id;
    let (_, bca) = create(
        &app,
        gid,
        &cookie,
        json!({"name": "BCA", "kind": "bank", "initial_balance": 50000}),
    )
    .await;
    let id = bca["id"].as_i64().unwrap();
    insert_tx(&pool, gid, id, user.id, "income", 100_000, "aaaaa").await;
    insert_tx(&pool, gid, id, user.id, "expense", 30_000, "bbbbb").await;
    insert_tx(&pool, gid, id, user.id, "expense", 10_000, "ccccc").await;
    let (_, body) = app
        .request(Method::GET, &wallets_path(gid), None, Some(&cookie))
        .await;
    let w = body
        .as_array()
        .unwrap()
        .iter()
        .find(|w| w["id"] == id)
        .unwrap();
    assert_eq!(w["balance"], 110_000);
    let (status, one) = app
        .request(
            Method::PATCH,
            &format!("{}/{id}", wallets_path(gid)),
            Some(json!({"name": "BCA Utama", "kind": "bank", "initial_balance": 50000})),
            Some(&cookie),
        )
        .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(one["balance"], 110_000);
    assert_eq!(one["name"], "BCA Utama");
}

#[sqlx::test(migrations = "./migrations")]
async fn patch_default_false_is_ignored(pool: PgPool) {
    let app = TestApp::new(pool).await;
    let (user, cookie) = app.login(1, "Anto").await;
    let gid = user.active_group_id;
    let (_, list) = app
        .request(Method::GET, &wallets_path(gid), None, Some(&cookie))
        .await;
    let id = list[0]["id"].as_i64().unwrap();
    let (status, w) = app
        .request(
            Method::PATCH,
            &format!("{}/{id}", wallets_path(gid)),
            Some(json!({"name": "Tunai", "kind": "cash", "is_default": false})),
            Some(&cookie),
        )
        .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(w["is_default"], true);
}

#[sqlx::test(migrations = "./migrations")]
async fn delete_moves_transactions_to_default(pool: PgPool) {
    let app = TestApp::new(pool.clone()).await;
    let (user, cookie) = app.login(1, "Anto").await;
    let gid = user.active_group_id;
    let (_, bca) = create(&app, gid, &cookie, json!({"name": "BCA", "kind": "bank"})).await;
    let id = bca["id"].as_i64().unwrap();
    insert_tx(&pool, gid, id, user.id, "income", 70_000, "aaaaa").await;
    let (status, _) = app
        .request(
            Method::DELETE,
            &format!("{}/{id}", wallets_path(gid)),
            None,
            Some(&cookie),
        )
        .await;
    assert_eq!(status, StatusCode::NO_CONTENT);
    let (_, body) = app
        .request(Method::GET, &wallets_path(gid), None, Some(&cookie))
        .await;
    let list = body.as_array().unwrap();
    assert_eq!(list.len(), 1);
    assert_eq!(list[0]["name"], "Tunai");
    assert_eq!(list[0]["balance"], 70_000);
}

#[sqlx::test(migrations = "./migrations")]
async fn delete_default_422(pool: PgPool) {
    let app = TestApp::new(pool).await;
    let (user, cookie) = app.login(1, "Anto").await;
    let gid = user.active_group_id;
    let (_, list) = app
        .request(Method::GET, &wallets_path(gid), None, Some(&cookie))
        .await;
    let id = list[0]["id"].as_i64().unwrap();
    let (status, body) = app
        .request(
            Method::DELETE,
            &format!("{}/{id}", wallets_path(gid)),
            None,
            Some(&cookie),
        )
        .await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(body["message"], "Kantong utama tidak bisa dihapus.");
}

#[sqlx::test(migrations = "./migrations")]
async fn non_member_404(pool: PgPool) {
    let app = TestApp::new(pool).await;
    let (user, _) = app.login(1, "Anto").await;
    let (_, other_cookie) = app.login(2, "Budi").await;
    let (status, _) = app
        .request(
            Method::GET,
            &wallets_path(user.active_group_id),
            None,
            Some(&other_cookie),
        )
        .await;
    assert_eq!(status, StatusCode::NOT_FOUND);
}

#[sqlx::test(migrations = "./migrations")]
async fn wallet_of_other_group_404(pool: PgPool) {
    let app = TestApp::new(pool.clone()).await;
    let (a, cookie) = app.login(1, "Anto").await;
    let ga = groups::create_shared(&pool, a.id, "Rumah").await.unwrap();
    let gb = a.active_group_id; // personal group of the same user
    let (_, list_b) = app
        .request(Method::GET, &wallets_path(gb), None, Some(&cookie))
        .await;
    let id_b = list_b[0]["id"].as_i64().unwrap();
    let body = json!({"name": "Hack", "kind": "cash"});
    let path = format!("{}/{id_b}", wallets_path(ga.id));
    let (status, _) = app
        .request(Method::PATCH, &path, Some(body), Some(&cookie))
        .await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    let (status, _) = app
        .request(Method::DELETE, &path, None, Some(&cookie))
        .await;
    assert_eq!(status, StatusCode::NOT_FOUND);
}

#[sqlx::test(migrations = "./migrations")]
async fn patch_default_true_moves_flag(pool: PgPool) {
    let app = TestApp::new(pool).await;
    let (user, cookie) = app.login(1, "Anto").await;
    let gid = user.active_group_id;
    let (_, bca) = create(&app, gid, &cookie, json!({"name": "BCA", "kind": "bank"})).await;
    let id = bca["id"].as_i64().unwrap();
    let (status, w) = app
        .request(
            Method::PATCH,
            &format!("{}/{id}", wallets_path(gid)),
            Some(json!({"name": "BCA", "kind": "bank", "is_default": true})),
            Some(&cookie),
        )
        .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(w["is_default"], true);
    let (_, list) = app
        .request(Method::GET, &wallets_path(gid), None, Some(&cookie))
        .await;
    let defaults: Vec<&Value> = list
        .as_array()
        .unwrap()
        .iter()
        .filter(|w| w["is_default"] == true)
        .collect();
    assert_eq!(defaults.len(), 1);
    assert_eq!(defaults[0]["id"], id);
}

#[sqlx::test(migrations = "./migrations")]
async fn patch_name_collision_422(pool: PgPool) {
    let app = TestApp::new(pool).await;
    let (user, cookie) = app.login(1, "Anto").await;
    let gid = user.active_group_id;
    let (_, bca) = create(&app, gid, &cookie, json!({"name": "BCA", "kind": "bank"})).await;
    let id = bca["id"].as_i64().unwrap();
    let (status, body) = app
        .request(
            Method::PATCH,
            &format!("{}/{id}", wallets_path(gid)),
            Some(json!({"name": "TUNAI", "kind": "bank"})),
            Some(&cookie),
        )
        .await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(body["message"], "Nama kantong sudah dipakai.");
}

#[sqlx::test(migrations = "./migrations")]
async fn non_member_mutations_404(pool: PgPool) {
    let app = TestApp::new(pool).await;
    let (user, owner_cookie) = app.login(1, "Anto").await;
    let gid = user.active_group_id;
    let (_, other) = app.login(2, "Budi").await;
    let (_, list) = app
        .request(Method::GET, &wallets_path(gid), None, Some(&owner_cookie))
        .await;
    let id = list[0]["id"].as_i64().unwrap();
    let body = json!({"name": "X", "kind": "cash"});
    let item = format!("{}/{id}", wallets_path(gid));
    let (s, _) = app
        .request(
            Method::POST,
            &wallets_path(gid),
            Some(body.clone()),
            Some(&other),
        )
        .await;
    assert_eq!(s, StatusCode::NOT_FOUND);
    let (s, _) = app
        .request(Method::PATCH, &item, Some(body), Some(&other))
        .await;
    assert_eq!(s, StatusCode::NOT_FOUND);
    let (s, _) = app.request(Method::DELETE, &item, None, Some(&other)).await;
    assert_eq!(s, StatusCode::NOT_FOUND);
}

#[sqlx::test(migrations = "./migrations")]
async fn non_json_post_415(pool: PgPool) {
    let app = TestApp::new(pool).await;
    let (user, cookie) = app.login(1, "Anto").await;
    let (status, _, _) = app
        .request_raw(
            Method::POST,
            &wallets_path(user.active_group_id),
            "name=X",
            Some("text/plain"),
            Some(&cookie),
        )
        .await;
    assert_eq!(status, StatusCode::UNSUPPORTED_MEDIA_TYPE);
}

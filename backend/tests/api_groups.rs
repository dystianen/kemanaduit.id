mod common;

use axum::http::{Method, StatusCode};
use common::TestApp;
use serde_json::{json, Value};
use sqlx::PgPool;

async fn new_group(app: &TestApp, cookie: &str, name: &str) -> i64 {
    let (st, body) = app
        .request(
            Method::POST,
            "/api/groups",
            Some(json!({"name": name})),
            Some(cookie),
        )
        .await;
    assert_eq!(st, StatusCode::CREATED, "{body}");
    body["id"].as_i64().unwrap()
}

async fn new_invite(app: &TestApp, gid: i64, cookie: &str) -> (StatusCode, Value) {
    app.request(
        Method::POST,
        &format!("/api/groups/{gid}/invites"),
        Some(json!({"label": "teman"})),
        Some(cookie),
    )
    .await
}

async fn accept(app: &TestApp, token: &str, cookie: &str) -> (StatusCode, Value) {
    app.request(
        Method::POST,
        &format!("/api/invites/{token}/accept"),
        Some(json!({})),
        Some(cookie),
    )
    .await
}

async fn preview_status(app: &TestApp, token: &str) -> String {
    let (st, body) = app
        .request(Method::GET, &format!("/api/invites/{token}"), None, None)
        .await;
    assert_eq!(st, StatusCode::OK, "{body}");
    body["status"].as_str().unwrap().to_string()
}

#[sqlx::test(migrations = "./migrations")]
async fn create_group_seeded_and_owner(pool: PgPool) {
    let app = TestApp::new(pool.clone()).await;
    let (_, a) = app.login(1, "Ani").await;
    let gid = new_group(&app, &a, "Keluarga").await;
    let (st, groups) = app
        .request(Method::GET, "/api/groups", None, Some(&a))
        .await;
    assert_eq!(st, StatusCode::OK);
    let g = groups
        .as_array()
        .unwrap()
        .iter()
        .find(|g| g["id"] == gid)
        .unwrap();
    assert_eq!(g["role"], "owner");
    assert_eq!(g["is_personal"], false);
    let (_, cats) = app
        .request(
            Method::GET,
            &format!("/api/groups/{gid}/categories"),
            None,
            Some(&a),
        )
        .await;
    assert_eq!(cats.as_array().unwrap().len(), 14);
    let (_, wallets) = app
        .request(
            Method::GET,
            &format!("/api/groups/{gid}/wallets"),
            None,
            Some(&a),
        )
        .await;
    assert_eq!(wallets.as_array().unwrap().len(), 1);
    let (st, _) = app
        .request(
            Method::POST,
            "/api/groups",
            Some(json!({"name": "  "})),
            Some(&a),
        )
        .await;
    assert_eq!(st, StatusCode::UNPROCESSABLE_ENTITY);
    let (st, body) = app
        .request(
            Method::PATCH,
            &format!("/api/groups/{gid}"),
            Some(json!({"name": "Rumah"})),
            Some(&a),
        )
        .await;
    assert_eq!(st, StatusCode::OK);
    assert_eq!(body["name"], "Rumah");
}

#[sqlx::test(migrations = "./migrations")]
async fn invite_flow(pool: PgPool) {
    let app = TestApp::new(pool.clone()).await;
    let (_, a) = app.login(1, "Ani").await;
    let (b_user, b) = app.login(2, "Budi").await;
    let (_, c) = app.login(3, "Cici").await;
    let gid = new_group(&app, &a, "Keluarga").await;
    let (st, inv) = new_invite(&app, gid, &a).await;
    assert_eq!(st, StatusCode::CREATED, "{inv}");
    let token = inv["token"].as_str().unwrap().to_string();
    assert_eq!(
        inv["url"],
        format!("http://localhost:5173/undangan/{token}")
    );
    assert_eq!(inv["label"], "teman");

    let (st, list) = app
        .request(
            Method::GET,
            &format!("/api/groups/{gid}/invites"),
            None,
            Some(&a),
        )
        .await;
    assert_eq!(st, StatusCode::OK);
    assert_eq!(list.as_array().unwrap().len(), 1);

    let (st, pv) = app
        .request(Method::GET, &format!("/api/invites/{token}"), None, None)
        .await;
    assert_eq!(st, StatusCode::OK);
    assert_eq!(pv["status"], "valid");
    assert_eq!(pv["group_name"], "Keluarga");
    assert_eq!(pv["inviter_name"], "Ani");

    let (st, g) = accept(&app, &token, &b).await;
    assert_eq!(st, StatusCode::OK, "{g}");
    assert_eq!(g["id"], gid);
    assert_eq!(g["role"], "member");
    assert_eq!(g["member_count"], 2);
    let active: i64 = sqlx::query_scalar("SELECT active_group_id FROM users WHERE id = $1")
        .bind(b_user.id)
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(active, gid);
    assert_eq!(preview_status(&app, &token).await, "used");

    let (st, body) = accept(&app, &token, &c).await;
    assert_eq!(st, StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(body["message"], "Link undangan sudah tidak berlaku.");

    let (_, list) = app
        .request(
            Method::GET,
            &format!("/api/groups/{gid}/invites"),
            None,
            Some(&a),
        )
        .await;
    assert!(list.as_array().unwrap().is_empty());
    let (st, members) = app
        .request(
            Method::GET,
            &format!("/api/groups/{gid}/members"),
            None,
            Some(&b),
        )
        .await;
    assert_eq!(st, StatusCode::OK);
    assert_eq!(members.as_array().unwrap().len(), 2);
}

#[sqlx::test(migrations = "./migrations")]
async fn invite_personal_422(pool: PgPool) {
    let app = TestApp::new(pool).await;
    let (user, a) = app.login(1, "Ani").await;
    let (st, body) = new_invite(&app, user.active_group_id, &a).await;
    assert_eq!(st, StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(
        body["message"],
        "Grup Personal tidak bisa mengundang anggota."
    );
}

#[sqlx::test(migrations = "./migrations")]
async fn member_cannot_create_invite_403(pool: PgPool) {
    let app = TestApp::new(pool).await;
    let (_, a) = app.login(1, "Ani").await;
    let (_, b) = app.login(2, "Budi").await;
    let (_, c) = app.login(3, "Cici").await;
    let gid = new_group(&app, &a, "Keluarga").await;
    let (_, inv) = new_invite(&app, gid, &a).await;
    let token = inv["token"].as_str().unwrap().to_string();
    assert_eq!(accept(&app, &token, &b).await.0, StatusCode::OK);
    assert_eq!(new_invite(&app, gid, &b).await.0, StatusCode::FORBIDDEN);
    let (st, _) = app
        .request(
            Method::GET,
            &format!("/api/groups/{gid}/invites"),
            None,
            Some(&b),
        )
        .await;
    assert_eq!(st, StatusCode::FORBIDDEN);
    assert_eq!(new_invite(&app, gid, &c).await.0, StatusCode::NOT_FOUND);
}

#[sqlx::test(migrations = "./migrations")]
async fn revoked_invite_422_on_accept(pool: PgPool) {
    let app = TestApp::new(pool).await;
    let (_, a) = app.login(1, "Ani").await;
    let (_, b) = app.login(2, "Budi").await;
    let gid = new_group(&app, &a, "Keluarga").await;
    let (_, inv) = new_invite(&app, gid, &a).await;
    let token = inv["token"].as_str().unwrap().to_string();
    let path = format!("/api/groups/{gid}/invites/{token}");
    assert_eq!(
        app.request(Method::DELETE, &path, None, Some(&b)).await.0,
        StatusCode::NOT_FOUND
    );
    assert_eq!(
        app.request(Method::DELETE, &path, None, Some(&a)).await.0,
        StatusCode::NO_CONTENT
    );
    assert_eq!(preview_status(&app, &token).await, "revoked");
    let (st, body) = accept(&app, &token, &b).await;
    assert_eq!(st, StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(body["message"], "Link undangan sudah tidak berlaku.");
    assert_eq!(
        app.request(Method::DELETE, &path, None, Some(&a)).await.0,
        StatusCode::NOT_FOUND
    );
}

#[sqlx::test(migrations = "./migrations")]
async fn expired_invite(pool: PgPool) {
    let app = TestApp::new(pool.clone()).await;
    let (_, a) = app.login(1, "Ani").await;
    let (_, b) = app.login(2, "Budi").await;
    let gid = new_group(&app, &a, "Keluarga").await;
    let (_, inv) = new_invite(&app, gid, &a).await;
    let token = inv["token"].as_str().unwrap().to_string();
    sqlx::query("UPDATE group_invites SET expires_at = now() - interval '1 hour' WHERE token = $1")
        .bind(&token)
        .execute(&pool)
        .await
        .unwrap();
    assert_eq!(preview_status(&app, &token).await, "expired");
    assert_eq!(
        accept(&app, &token, &b).await.0,
        StatusCode::UNPROCESSABLE_ENTITY
    );
    let (_, list) = app
        .request(
            Method::GET,
            &format!("/api/groups/{gid}/invites"),
            None,
            Some(&a),
        )
        .await;
    assert!(list.as_array().unwrap().is_empty());
    let (st, _) = app
        .request(Method::GET, "/api/invites/nope", None, None)
        .await;
    assert_eq!(st, StatusCode::NOT_FOUND);
}

#[sqlx::test(migrations = "./migrations")]
async fn already_member_does_not_consume(pool: PgPool) {
    let app = TestApp::new(pool).await;
    let (_, a) = app.login(1, "Ani").await;
    let (_, b) = app.login(2, "Budi").await;
    let gid = new_group(&app, &a, "Keluarga").await;
    let (_, inv) = new_invite(&app, gid, &a).await;
    let token = inv["token"].as_str().unwrap().to_string();
    let (st, body) = accept(&app, &token, &a).await;
    assert_eq!(st, StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(body["message"], "Kamu sudah menjadi anggota grup ini.");
    assert_eq!(preview_status(&app, &token).await, "valid");
    assert_eq!(accept(&app, &token, &b).await.0, StatusCode::OK);
}

#[sqlx::test(migrations = "./migrations")]
async fn member_leave_204(pool: PgPool) {
    let app = TestApp::new(pool).await;
    let (_, a) = app.login(1, "Ani").await;
    let (b_user, b) = app.login(2, "Budi").await;
    let gid = new_group(&app, &a, "Keluarga").await;
    let (_, inv) = new_invite(&app, gid, &a).await;
    let token = inv["token"].as_str().unwrap().to_string();
    accept(&app, &token, &b).await;
    let (st, _) = app
        .request(
            Method::DELETE,
            &format!("/api/groups/{gid}/members/{}", b_user.id),
            None,
            Some(&b),
        )
        .await;
    assert_eq!(st, StatusCode::NO_CONTENT);
    let (st, _) = app
        .request(
            Method::GET,
            &format!("/api/groups/{gid}/members"),
            None,
            Some(&b),
        )
        .await;
    assert_eq!(st, StatusCode::NOT_FOUND);
}

#[sqlx::test(migrations = "./migrations")]
async fn revoke_via_other_group_404(pool: PgPool) {
    let app = TestApp::new(pool).await;
    let (_, a) = app.login(1, "Ani").await;
    let g1 = new_group(&app, &a, "Satu").await;
    let g2 = new_group(&app, &a, "Dua").await;
    let (_, inv) = new_invite(&app, g1, &a).await;
    let token = inv["token"].as_str().unwrap().to_string();
    let (st, _) = app
        .request(
            Method::DELETE,
            &format!("/api/groups/{g2}/invites/{token}"),
            None,
            Some(&a),
        )
        .await;
    assert_eq!(st, StatusCode::NOT_FOUND);
    assert_eq!(preview_status(&app, &token).await, "valid");
}

#[sqlx::test(migrations = "./migrations")]
async fn accept_unknown_token_404(pool: PgPool) {
    let app = TestApp::new(pool).await;
    let (_, a) = app.login(1, "Ani").await;
    assert_eq!(accept(&app, "nope", &a).await.0, StatusCode::NOT_FOUND);
}

#[sqlx::test(migrations = "./migrations")]
async fn member_cannot_rename_403(pool: PgPool) {
    let app = TestApp::new(pool).await;
    let (_, a) = app.login(1, "Ani").await;
    let (_, b) = app.login(2, "Budi").await;
    let gid = new_group(&app, &a, "Keluarga").await;
    let (_, inv) = new_invite(&app, gid, &a).await;
    accept(&app, inv["token"].as_str().unwrap(), &b).await;
    let (st, _) = app
        .request(
            Method::PATCH,
            &format!("/api/groups/{gid}"),
            Some(json!({"name": "X"})),
            Some(&b),
        )
        .await;
    assert_eq!(st, StatusCode::FORBIDDEN);
}

#[sqlx::test(migrations = "./migrations")]
async fn personal_group_invite_not_acceptable(pool: PgPool) {
    let app = TestApp::new(pool.clone()).await;
    let (a_user, _) = app.login(1, "Ani").await;
    let (_, b) = app.login(2, "Budi").await;
    sqlx::query("INSERT INTO group_invites (token, group_id, created_by, expires_at) VALUES ('ptok', $1, $2, now() + interval '1 hour')")
        .bind(a_user.active_group_id)
        .bind(a_user.id)
        .execute(&pool)
        .await
        .unwrap();
    let (st, body) = accept(&app, "ptok", &b).await;
    assert_eq!(st, StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(body["message"], "Link undangan sudah tidak berlaku.");
}

async fn count(pool: &PgPool, table: &str, gid: i64) -> i64 {
    sqlx::query_scalar(&format!("SELECT count(*) FROM {table} WHERE group_id = $1"))
        .bind(gid)
        .fetch_one(pool)
        .await
        .unwrap()
}

async fn add_tx(app: &TestApp, gid: i64, cookie: &str) {
    let (_, cats) = app
        .request(
            Method::GET,
            &format!("/api/groups/{gid}/categories"),
            None,
            Some(cookie),
        )
        .await;
    let cat = cats
        .as_array()
        .unwrap()
        .iter()
        .find(|c| c["kind"] == "expense")
        .unwrap()["id"]
        .as_i64()
        .unwrap();
    let (st, body) = app
        .request(
            Method::POST,
            &format!("/api/groups/{gid}/transactions"),
            Some(json!({"kind": "expense", "amount": 1000, "category_id": cat})),
            Some(cookie),
        )
        .await;
    assert_eq!(st, StatusCode::CREATED, "{body}");
}

async fn delete_group(app: &TestApp, gid: i64, cookie: &str) -> (StatusCode, Value) {
    app.request(
        Method::DELETE,
        &format!("/api/groups/{gid}"),
        None,
        Some(cookie),
    )
    .await
}

#[sqlx::test(migrations = "./migrations")]
async fn owner_deletes_shared_group(pool: PgPool) {
    let app = TestApp::new(pool.clone()).await;
    let (a_user, a) = app.login(1, "Ani").await;
    let (b_user, b) = app.login(2, "Budi").await;
    let gid = new_group(&app, &a, "Keluarga").await;
    let other = new_group(&app, &a, "Kantor").await;
    let (_, inv) = new_invite(&app, gid, &a).await;
    let token = inv["token"].as_str().unwrap().to_string();
    assert_eq!(accept(&app, &token, &b).await.0, StatusCode::OK);
    new_invite(&app, gid, &a).await;
    add_tx(&app, gid, &a).await;
    add_tx(&app, gid, &b).await;
    add_tx(&app, other, &a).await;
    // Both users are looking at the group being deleted.
    sqlx::query("UPDATE users SET active_group_id = $1 WHERE id IN ($2, $3)")
        .bind(gid)
        .bind(a_user.id)
        .bind(b_user.id)
        .execute(&pool)
        .await
        .unwrap();
    let other_tx = count(&pool, "transactions", other).await;
    let other_wallets = count(&pool, "wallets", other).await;
    let other_cats = count(&pool, "categories", other).await;
    assert!(count(&pool, "transactions", gid).await >= 2);

    let (st, _) = delete_group(&app, gid, &a).await;
    assert_eq!(st, StatusCode::NO_CONTENT);

    let groups_left: i64 = sqlx::query_scalar("SELECT count(*) FROM groups WHERE id = $1")
        .bind(gid)
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(groups_left, 0);
    for t in [
        "transactions",
        "wallets",
        "categories",
        "group_members",
        "group_invites",
        "pending_prompts",
    ] {
        assert_eq!(count(&pool, t, gid).await, 0, "{t}");
    }
    for u in [&a_user, &b_user] {
        let active: i64 = sqlx::query_scalar("SELECT active_group_id FROM users WHERE id = $1")
            .bind(u.id)
            .fetch_one(&pool)
            .await
            .unwrap();
        assert_eq!(active, u.active_group_id, "falls back to Personal");
    }
    assert_eq!(count(&pool, "transactions", other).await, other_tx);
    assert_eq!(count(&pool, "wallets", other).await, other_wallets);
    assert_eq!(count(&pool, "categories", other).await, other_cats);
    let (st, me) = app.request(Method::GET, "/api/me", None, Some(&b)).await;
    assert_eq!(st, StatusCode::OK, "{me}");

    // Second delete: gone.
    assert_eq!(delete_group(&app, gid, &a).await.0, StatusCode::NOT_FOUND);
}

#[sqlx::test(migrations = "./migrations")]
async fn delete_member_403_nonmember_404(pool: PgPool) {
    let app = TestApp::new(pool.clone()).await;
    let (_, a) = app.login(1, "Ani").await;
    let (_, b) = app.login(2, "Budi").await;
    let (_, c) = app.login(3, "Cici").await;
    let gid = new_group(&app, &a, "Keluarga").await;
    let (_, inv) = new_invite(&app, gid, &a).await;
    let token = inv["token"].as_str().unwrap().to_string();
    accept(&app, &token, &b).await;
    assert_eq!(delete_group(&app, gid, &b).await.0, StatusCode::FORBIDDEN);
    assert_eq!(delete_group(&app, gid, &c).await.0, StatusCode::NOT_FOUND);
    let left: i64 = sqlx::query_scalar("SELECT count(*) FROM groups WHERE id = $1")
        .bind(gid)
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(left, 1);
}

#[sqlx::test(migrations = "./migrations")]
async fn delete_personal_422_in_both_languages(pool: PgPool) {
    let app = TestApp::new(pool.clone()).await;
    let (user, a) = app.login(1, "Ani").await;
    let personal = user.active_group_id;
    let (st, body) = delete_group(&app, personal, &a).await;
    assert_eq!(st, StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(body["message"], "Grup Personal tidak bisa dihapus.");
    let (st, _) = app
        .request(
            Method::PATCH,
            "/api/me",
            Some(json!({"language": "en"})),
            Some(&a),
        )
        .await;
    assert_eq!(st, StatusCode::OK);
    let (st, body) = delete_group(&app, personal, &a).await;
    assert_eq!(st, StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(body["message"], "Your Personal group can't be deleted.");
    assert!(count(&pool, "wallets", personal).await > 0);
}

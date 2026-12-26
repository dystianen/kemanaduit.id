mod common;

use axum::http::{Method, StatusCode};
use cash_tracker::domain::groups;
use common::TestApp;
use serde_json::{json, Value};
use sqlx::PgPool;

fn txs(gid: i64) -> String {
    format!("/api/groups/{gid}/transactions")
}

async fn category_id(app: &TestApp, gid: i64, cookie: &str, kind: &str) -> i64 {
    let (status, body) = app
        .request(
            Method::GET,
            &format!("/api/groups/{gid}/categories"),
            None,
            Some(cookie),
        )
        .await;
    assert_eq!(status, StatusCode::OK);
    body.as_array()
        .unwrap()
        .iter()
        .find(|c| c["kind"] == kind)
        .unwrap()["id"]
        .as_i64()
        .unwrap()
}

async fn post(app: &TestApp, gid: i64, cookie: &str, body: Value) -> (StatusCode, Value) {
    app.request(Method::POST, &txs(gid), Some(body), Some(cookie))
        .await
}

#[sqlx::test(migrations = "./migrations")]
async fn create_defaults_wallet_and_date(pool: PgPool) {
    let app = TestApp::new(pool).await;
    let (user, cookie) = app.login(1, "Anto").await;
    let gid = user.active_group_id;
    let cat = category_id(&app, gid, &cookie, "expense").await;
    let (status, tx) = post(
        &app,
        gid,
        &cookie,
        json!({"kind": "expense", "amount": 18000, "category_id": cat, "note": "  kopi "}),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED);
    assert_eq!(tx["amount"], 18000);
    assert_eq!(tx["note"], "kopi");
    assert_eq!(tx["source"], "web");
    assert_eq!(tx["wallet"]["name"], "Tunai");
    assert_eq!(tx["category"]["id"], cat);
    assert_eq!(tx["created_by"]["id"], user.id);
    assert_eq!(tx["created_by"]["display_name"], "Anto");
    let short = tx["short_id"].as_str().unwrap();
    assert_eq!(short.len(), 5);
    let today = cash_tracker::domain::period::today_in(&user.timezone, chrono::Utc::now());
    assert_eq!(tx["occurred_on"], today.to_string());
    assert!(tx["created_at"].is_string());

    let (status, got) = app
        .request(Method::GET, &txs(gid), None, Some(&cookie))
        .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(got["items"].as_array().unwrap().len(), 1);
    assert_eq!(got["next_cursor"], Value::Null);
}

#[sqlx::test(migrations = "./migrations")]
async fn amount_zero_422(pool: PgPool) {
    let app = TestApp::new(pool).await;
    let (user, cookie) = app.login(1, "Anto").await;
    let (status, body) = post(
        &app,
        user.active_group_id,
        &cookie,
        json!({"kind": "expense", "amount": 0, "note": "x"}),
    )
    .await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(body["message"], "Jumlah harus lebih dari 0.");
}

#[sqlx::test(migrations = "./migrations")]
async fn category_from_other_group_422(pool: PgPool) {
    let app = TestApp::new(pool).await;
    let (a, cookie_a) = app.login(1, "Anto").await;
    let (b, cookie_b) = app.login(2, "Budi").await;
    let foreign = category_id(&app, b.active_group_id, &cookie_b, "expense").await;
    let (status, body) = post(
        &app,
        a.active_group_id,
        &cookie_a,
        json!({"kind": "expense", "amount": 1000, "category_id": foreign}),
    )
    .await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(body["message"], "Kategori tidak valid.");

    let (_, wallets) = app
        .request(
            Method::GET,
            &format!("/api/groups/{}/wallets", b.active_group_id),
            None,
            Some(&cookie_b),
        )
        .await;
    let foreign_wallet = wallets[0]["id"].clone();
    let (status, body) = post(
        &app,
        a.active_group_id,
        &cookie_a,
        json!({"kind": "expense", "amount": 1000, "wallet_id": foreign_wallet}),
    )
    .await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(body["message"], "Kantong tidak valid.");
}

#[sqlx::test(migrations = "./migrations")]
async fn income_with_expense_category_422(pool: PgPool) {
    let app = TestApp::new(pool).await;
    let (user, cookie) = app.login(1, "Anto").await;
    let gid = user.active_group_id;
    let cat = category_id(&app, gid, &cookie, "expense").await;
    let (status, body) = post(
        &app,
        gid,
        &cookie,
        json!({"kind": "income", "amount": 1000, "category_id": cat}),
    )
    .await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(body["message"], "Kategori tidak valid.");
}

#[sqlx::test(migrations = "./migrations")]
async fn list_filters_and_cursor(pool: PgPool) {
    let app = TestApp::new(pool).await;
    let (user, cookie) = app.login(1, "Anto").await;
    let gid = user.active_group_id;
    for i in 0..60 {
        let (kind, note) = if i % 6 == 0 {
            ("income", "gaji")
        } else if i % 2 == 0 {
            ("expense", "kopi susu")
        } else {
            ("expense", "bensin")
        };
        let day = 1 + (i % 28);
        let (status, _) = post(
            &app,
            gid,
            &cookie,
            json!({"kind": kind, "amount": 1000 + i, "note": note,
                   "occurred_on": format!("2026-03-{day:02}")}),
        )
        .await;
        assert_eq!(status, StatusCode::CREATED);
    }
    let (status, p1) = app
        .request(Method::GET, &txs(gid), None, Some(&cookie))
        .await;
    assert_eq!(status, StatusCode::OK);
    let items1 = p1["items"].as_array().unwrap();
    assert_eq!(items1.len(), 50);
    let cursor = p1["next_cursor"].as_str().unwrap().to_string();
    let (_, p2) = app
        .request(
            Method::GET,
            &format!("{}?cursor={cursor}", txs(gid)),
            None,
            Some(&cookie),
        )
        .await;
    let items2 = p2["items"].as_array().unwrap();
    assert_eq!(items2.len(), 10);
    assert_eq!(p2["next_cursor"], Value::Null);
    let mut ids: Vec<i64> = items1
        .iter()
        .chain(items2)
        .map(|t| t["id"].as_i64().unwrap())
        .collect();
    ids.sort();
    ids.dedup();
    assert_eq!(ids.len(), 60);
    // ordering: occurred_on DESC
    let dates: Vec<&str> = items1
        .iter()
        .chain(items2)
        .map(|t| t["occurred_on"].as_str().unwrap())
        .collect();
    assert!(dates.windows(2).all(|w| w[0] >= w[1]));

    let (_, inc) = app
        .request(
            Method::GET,
            &format!("{}?kind=income&limit=200", txs(gid)),
            None,
            Some(&cookie),
        )
        .await;
    assert_eq!(inc["items"].as_array().unwrap().len(), 10);
    let (_, kopi) = app
        .request(
            Method::GET,
            &format!("{}?q=KOPI", txs(gid)),
            None,
            Some(&cookie),
        )
        .await;
    assert_eq!(kopi["items"].as_array().unwrap().len(), 20);
    let (_, none) = app
        .request(
            Method::GET,
            &format!("{}?q=%25", txs(gid)),
            None,
            Some(&cookie),
        )
        .await;
    assert_eq!(none["items"].as_array().unwrap().len(), 0);
    let (_, range) = app
        .request(
            Method::GET,
            &format!("{}?from=2026-03-01&to=2026-03-01&limit=5", txs(gid)),
            None,
            Some(&cookie),
        )
        .await;
    assert!(range["items"]
        .as_array()
        .unwrap()
        .iter()
        .all(|t| t["occurred_on"] == "2026-03-01"));
    let (status, bad) = app
        .request(
            Method::GET,
            &format!("{}?cursor=garbage", txs(gid)),
            None,
            Some(&cookie),
        )
        .await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(bad["message"], "Cursor tidak valid.");
}

#[sqlx::test(migrations = "./migrations")]
async fn member_can_edit_others_tx_sets_updated_by(pool: PgPool) {
    let app = TestApp::new(pool.clone()).await;
    let (owner, cookie_o) = app.login(1, "Anto").await;
    let (member, cookie_m) = app.login(2, "Budi").await;
    let shared = groups::create_shared(&pool, owner.id, "Rumah")
        .await
        .unwrap();
    sqlx::query("INSERT INTO group_members (group_id, user_id, role) VALUES ($1, $2, 'member')")
        .bind(shared.id)
        .bind(member.id)
        .execute(&pool)
        .await
        .unwrap();
    let (_, tx) = post(
        &app,
        shared.id,
        &cookie_o,
        json!({"kind": "expense", "amount": 5000, "note": "air"}),
    )
    .await;
    let id = tx["id"].as_i64().unwrap();
    let (status, patched) = app
        .request(
            Method::PATCH,
            &format!("{}/{id}", txs(shared.id)),
            Some(json!({"amount": 7000})),
            Some(&cookie_m),
        )
        .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(patched["amount"], 7000);
    assert_eq!(patched["note"], "air");
    assert_eq!(patched["created_by"]["id"], owner.id);
    let updated_by: Option<i64> =
        sqlx::query_scalar("SELECT updated_by FROM transactions WHERE id = $1")
            .bind(id)
            .fetch_one(&pool)
            .await
            .unwrap();
    assert_eq!(updated_by, Some(member.id));
}

#[sqlx::test(migrations = "./migrations")]
async fn patch_category_null_clears_and_kind_change_resets(pool: PgPool) {
    let app = TestApp::new(pool).await;
    let (user, cookie) = app.login(1, "Anto").await;
    let gid = user.active_group_id;
    let cat = category_id(&app, gid, &cookie, "expense").await;
    let (_, tx) = post(
        &app,
        gid,
        &cookie,
        json!({"kind": "expense", "amount": 100, "category_id": cat}),
    )
    .await;
    let path = format!("{}/{}", txs(gid), tx["id"]);
    let (_, t) = app
        .request(
            Method::PATCH,
            &path,
            Some(json!({"note": "x"})),
            Some(&cookie),
        )
        .await;
    assert_eq!(t["category"]["id"], cat);
    let (_, t) = app
        .request(
            Method::PATCH,
            &path,
            Some(json!({"kind": "income"})),
            Some(&cookie),
        )
        .await;
    assert_eq!(t["kind"], "income");
    assert_eq!(t["category"], Value::Null);
    let (_, t) = app
        .request(
            Method::PATCH,
            &path,
            Some(json!({"kind": "expense", "category_id": cat})),
            Some(&cookie),
        )
        .await;
    assert_eq!(t["category"]["id"], cat);
    let (_, t) = app
        .request(
            Method::PATCH,
            &path,
            Some(json!({"category_id": null})),
            Some(&cookie),
        )
        .await;
    assert_eq!(t["category"], Value::Null);
}

#[sqlx::test(migrations = "./migrations")]
async fn patch_tx_via_other_group_path_404(pool: PgPool) {
    let app = TestApp::new(pool.clone()).await;
    let (user, cookie) = app.login(1, "Anto").await;
    let personal = user.active_group_id;
    let shared = groups::create_shared(&pool, user.id, "Rumah")
        .await
        .unwrap();
    let (_, tx) = post(
        &app,
        shared.id,
        &cookie,
        json!({"kind": "expense", "amount": 5000, "note": "air"}),
    )
    .await;
    let id = tx["id"].as_i64().unwrap();
    let (status, _) = app
        .request(
            Method::PATCH,
            &format!("{}/{id}", txs(personal)),
            Some(json!({"amount": 1})),
            Some(&cookie),
        )
        .await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    let (status, _) = app
        .request(
            Method::DELETE,
            &format!("{}/{id}", txs(personal)),
            None,
            Some(&cookie),
        )
        .await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    let (status, _) = app
        .request(
            Method::GET,
            &format!("{}/{id}", txs(personal)),
            None,
            Some(&cookie),
        )
        .await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    let (amount, updated_by): (i64, Option<i64>) =
        sqlx::query_as("SELECT amount, updated_by FROM transactions WHERE id = $1")
            .bind(id)
            .fetch_one(&pool)
            .await
            .unwrap();
    assert_eq!((amount, updated_by), (5000, None));
}

#[sqlx::test(migrations = "./migrations")]
async fn non_member_404(pool: PgPool) {
    let app = TestApp::new(pool).await;
    let (a, _) = app.login(1, "Anto").await;
    let (_, cookie_b) = app.login(2, "Budi").await;
    let (status, _) = app
        .request(Method::GET, &txs(a.active_group_id), None, Some(&cookie_b))
        .await;
    assert_eq!(status, StatusCode::NOT_FOUND);
}

#[sqlx::test(migrations = "./migrations")]
async fn delete_204_then_404(pool: PgPool) {
    let app = TestApp::new(pool).await;
    let (user, cookie) = app.login(1, "Anto").await;
    let gid = user.active_group_id;
    let (_, tx) = post(&app, gid, &cookie, json!({"kind": "income", "amount": 100})).await;
    let path = format!("{}/{}", txs(gid), tx["id"]);
    let (status, _) = app
        .request(Method::DELETE, &path, None, Some(&cookie))
        .await;
    assert_eq!(status, StatusCode::NO_CONTENT);
    let (status, _) = app
        .request(Method::DELETE, &path, None, Some(&cookie))
        .await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    let (status, _) = app.request(Method::GET, &path, None, Some(&cookie)).await;
    assert_eq!(status, StatusCode::NOT_FOUND);
}

#[sqlx::test(migrations = "./migrations")]
async fn deleted_transactions_are_archived_and_can_be_restored(pool: PgPool) {
    let app = TestApp::new(pool).await;
    let (user, cookie) = app.login(1, "Anto").await;
    let (_, cookie_b) = app.login(2, "Budi").await;
    let gid = user.active_group_id;
    let wallets = format!("/api/groups/{gid}/wallets");
    let (_, cash) = app
        .request(
            Method::POST,
            &wallets,
            Some(json!({"name": "Dompet", "kind": "cash", "initial_balance": 0})),
            Some(&cookie),
        )
        .await;
    let (_, tx) = post(
        &app,
        gid,
        &cookie,
        json!({"kind": "income", "amount": 2_500_000, "wallet_id": cash["id"], "note": "gaji"}),
    )
    .await;
    let path = format!("{}/{}", txs(gid), tx["id"]);
    let (status, _) = app
        .request(Method::DELETE, &path, None, Some(&cookie))
        .await;
    assert_eq!(status, StatusCode::NO_CONTENT);

    let (by, via): (Option<i64>, String) =
        sqlx::query_as("SELECT deleted_by, via FROM deleted_transactions WHERE id = $1")
            .bind(tx["id"].as_i64().unwrap())
            .fetch_one(&app.pool)
            .await
            .unwrap();
    assert_eq!((by, via.as_str()), (Some(user.id), "web"));

    // Its wallet is gone meanwhile: it comes back in the default wallet.
    let (status, _) = app
        .request(
            Method::DELETE,
            &format!("{wallets}/{}", cash["id"]),
            None,
            Some(&cookie),
        )
        .await;
    assert_eq!(status, StatusCode::NO_CONTENT);

    let restore = format!("{path}/restore");
    let (status, _) = app
        .request(Method::POST, &restore, None, Some(&cookie_b))
        .await;
    assert_eq!(status, StatusCode::NOT_FOUND, "not a member");
    let (status, back) = app
        .request(Method::POST, &restore, None, Some(&cookie))
        .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(back["id"], tx["id"]);
    assert_eq!(back["short_id"], tx["short_id"]);
    assert_eq!(back["amount"], 2_500_000);
    assert_eq!(back["note"], "gaji");
    assert_ne!(back["wallet"]["id"], cash["id"]);

    let (status, _) = app.request(Method::GET, &path, None, Some(&cookie)).await;
    assert_eq!(status, StatusCode::OK);
    let (status, _) = app
        .request(Method::POST, &restore, None, Some(&cookie))
        .await;
    assert_eq!(status, StatusCode::NOT_FOUND, "already restored");
}

#[sqlx::test(migrations = "./migrations")]
async fn invalid_query_params_422_indonesian(pool: PgPool) {
    let app = TestApp::new(pool).await;
    let (user, cookie) = app.login(1, "Anto").await;
    for qs in ["kind=foo", "limit=abc", "from=2026-13-01"] {
        let (status, body) = app
            .request(
                Method::GET,
                &format!("{}?{qs}", txs(user.active_group_id)),
                None,
                Some(&cookie),
            )
            .await;
        assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY, "{qs}");
        assert_eq!(body["message"], "Parameter tidak valid.", "{qs}");
    }
}

#[sqlx::test(migrations = "./migrations")]
async fn patch_with_other_group_refs_422(pool: PgPool) {
    let app = TestApp::new(pool).await;
    let (a, cookie_a) = app.login(1, "Anto").await;
    let (b, cookie_b) = app.login(2, "Budi").await;
    let gid = a.active_group_id;
    let (_, tx) = post(
        &app,
        gid,
        &cookie_a,
        json!({"kind": "expense", "amount": 100}),
    )
    .await;
    let path = format!("{}/{}", txs(gid), tx["id"]);
    let foreign_cat = category_id(&app, b.active_group_id, &cookie_b, "expense").await;
    let (status, body) = app
        .request(
            Method::PATCH,
            &path,
            Some(json!({"category_id": foreign_cat})),
            Some(&cookie_a),
        )
        .await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(body["message"], "Kategori tidak valid.");
    let (_, wallets) = app
        .request(
            Method::GET,
            &format!("/api/groups/{}/wallets", b.active_group_id),
            None,
            Some(&cookie_b),
        )
        .await;
    let (status, body) = app
        .request(
            Method::PATCH,
            &path,
            Some(json!({"wallet_id": wallets[0]["id"]})),
            Some(&cookie_a),
        )
        .await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(body["message"], "Kantong tidak valid.");
}

#[sqlx::test(migrations = "./migrations")]
async fn limit_bounds_and_note_length_and_created_by(pool: PgPool) {
    let app = TestApp::new(pool.clone()).await;
    let (owner, cookie_o) = app.login(1, "Anto").await;
    let (member, cookie_m) = app.login(2, "Budi").await;
    let shared = groups::create_shared(&pool, owner.id, "Rumah")
        .await
        .unwrap();
    sqlx::query("INSERT INTO group_members (group_id, user_id, role) VALUES ($1, $2, 'member')")
        .bind(shared.id)
        .bind(member.id)
        .execute(&pool)
        .await
        .unwrap();
    let gid = shared.id;
    for (cookie, day) in [
        (&cookie_o, 1),
        (&cookie_o, 2),
        (&cookie_m, 3),
        (&cookie_m, 4),
    ] {
        post(
            &app,
            gid,
            cookie,
            json!({"kind": "expense", "amount": 100, "occurred_on": format!("2026-04-{day:02}")}),
        )
        .await;
    }
    let (_, r) = app
        .request(
            Method::GET,
            &format!("{}?limit=0", txs(gid)),
            None,
            Some(&cookie_o),
        )
        .await;
    assert_eq!(r["items"].as_array().unwrap().len(), 1);
    assert!(r["next_cursor"].is_string());
    let (_, r) = app
        .request(
            Method::GET,
            &format!("{}?limit=500", txs(gid)),
            None,
            Some(&cookie_o),
        )
        .await;
    assert!(r["items"].as_array().unwrap().len() <= 200);
    let (_, r) = app
        .request(
            Method::GET,
            &format!("{}?created_by={}", txs(gid), member.id),
            None,
            Some(&cookie_o),
        )
        .await;
    let items = r["items"].as_array().unwrap();
    assert_eq!(items.len(), 2);
    assert!(items.iter().all(|t| t["created_by"]["id"] == member.id));
    let (_, r) = app
        .request(
            Method::GET,
            &format!("{}?from=2026-04-02&to=2026-04-04", txs(gid)),
            None,
            Some(&cookie_o),
        )
        .await;
    assert_eq!(r["items"].as_array().unwrap().len(), 3);
    let (status, body) = post(
        &app,
        gid,
        &cookie_o,
        json!({"kind": "expense", "amount": 100, "note": "x".repeat(201)}),
    )
    .await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(body["message"], "Catatan maksimal 200 karakter.");
}

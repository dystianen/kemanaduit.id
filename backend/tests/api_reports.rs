mod common;

use axum::http::{Method, StatusCode};
use common::TestApp;
use serde_json::Value;
use sqlx::PgPool;

async fn wallet_id(pool: &PgPool, gid: i64) -> i64 {
    sqlx::query_scalar("SELECT id FROM wallets WHERE group_id = $1 AND is_default")
        .bind(gid)
        .fetch_one(pool)
        .await
        .unwrap()
}

async fn category_id(pool: &PgPool, gid: i64, kind: &str) -> i64 {
    sqlx::query_scalar(
        "SELECT id FROM categories WHERE group_id = $1 AND kind = $2 ORDER BY id LIMIT 1",
    )
    .bind(gid)
    .bind(kind)
    .fetch_one(pool)
    .await
    .unwrap()
}

#[allow(clippy::too_many_arguments)]
async fn insert_tx(
    pool: &PgPool,
    gid: i64,
    uid: i64,
    kind: &str,
    amount: i64,
    category: Option<i64>,
    date: &str,
    short_id: &str,
) {
    let wallet = wallet_id(pool, gid).await;
    sqlx::query(
        "INSERT INTO transactions (short_id, group_id, kind, amount, category_id, wallet_id, occurred_on, source, created_by) \
         VALUES ($1, $2, $3, $4, $5, $6, $7::date, 'web', $8)",
    )
    .bind(short_id)
    .bind(gid)
    .bind(kind)
    .bind(amount)
    .bind(category)
    .bind(wallet)
    .bind(date)
    .bind(uid)
    .execute(pool)
    .await
    .unwrap();
}

async fn get(app: &TestApp, cookie: &str, path: &str) -> (StatusCode, Value) {
    app.request(Method::GET, path, None, Some(cookie)).await
}

#[sqlx::test(migrations = "./migrations")]
async fn daily_fills_empty_days(pool: PgPool) {
    let app = TestApp::new(pool.clone()).await;
    let (user, cookie) = app.login(1, "Anto").await;
    let gid = user.active_group_id;
    insert_tx(
        &pool,
        gid,
        user.id,
        "expense",
        25_000,
        None,
        "2026-03-02",
        "aaaaa",
    )
    .await;
    insert_tx(
        &pool,
        gid,
        user.id,
        "expense",
        5_000,
        None,
        "2026-03-02",
        "aaaab",
    )
    .await;
    insert_tx(
        &pool,
        gid,
        user.id,
        "income",
        9_000,
        None,
        "2026-03-02",
        "aaaac",
    )
    .await;

    let (status, body) = get(
        &app,
        &cookie,
        &format!("/api/groups/{gid}/reports/daily?kind=expense&from=2026-03-01&to=2026-03-03"),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    let days: Vec<(String, i64)> = body
        .as_array()
        .unwrap()
        .iter()
        .map(|d| {
            (
                d["date"].as_str().unwrap().to_string(),
                d["total"].as_i64().unwrap(),
            )
        })
        .collect();
    assert_eq!(
        days,
        vec![
            ("2026-03-01".to_string(), 0),
            ("2026-03-02".to_string(), 30_000),
            ("2026-03-03".to_string(), 0)
        ]
    );
}

#[sqlx::test(migrations = "./migrations")]
async fn overview_numbers(pool: PgPool) {
    let app = TestApp::new(pool.clone()).await;
    let (user, cookie) = app.login(1, "Anto").await;
    let gid = user.active_group_id;
    insert_tx(
        &pool,
        gid,
        user.id,
        "income",
        5_000_000,
        None,
        "2026-03-01",
        "bbbb1",
    )
    .await;
    insert_tx(
        &pool,
        gid,
        user.id,
        "expense",
        25_000,
        None,
        "2026-03-05",
        "bbbb2",
    )
    .await;
    insert_tx(
        &pool,
        gid,
        user.id,
        "expense",
        18_000,
        None,
        "2026-03-10",
        "bbbb3",
    )
    .await;
    insert_tx(
        &pool,
        gid,
        user.id,
        "expense",
        7_000,
        None,
        "2026-02-10",
        "bbbb4",
    )
    .await;

    let (status, body) = get(
        &app,
        &cookie,
        &format!("/api/groups/{gid}/reports/overview?from=2026-03-01&to=2026-03-31"),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["income"], 5_000_000);
    assert_eq!(body["expense"], 43_000);
    assert_eq!(body["net"], 4_957_000);
    // wallet balances are all-time, including the out-of-range expense
    assert_eq!(body["total_balance"], 5_000_000 - 25_000 - 18_000 - 7_000);
    assert_eq!(body["wallets"].as_array().unwrap().len(), 1);
    assert_eq!(body["wallets"][0]["name"], "Tunai");
    assert_eq!(body["wallets"][0]["kind"], "cash");
    assert_eq!(body["recent"].as_array().unwrap().len(), 4);
}

#[sqlx::test(migrations = "./migrations")]
async fn summary_groups_null_category(pool: PgPool) {
    let app = TestApp::new(pool.clone()).await;
    let (user, cookie) = app.login(1, "Anto").await;
    let gid = user.active_group_id;
    let cat = category_id(&pool, gid, "expense").await;
    insert_tx(
        &pool,
        gid,
        user.id,
        "expense",
        10_000,
        Some(cat),
        "2026-03-05",
        "cccc1",
    )
    .await;
    insert_tx(
        &pool,
        gid,
        user.id,
        "expense",
        20_000,
        None,
        "2026-03-06",
        "cccc2",
    )
    .await;
    insert_tx(
        &pool,
        gid,
        user.id,
        "expense",
        5_000,
        None,
        "2026-03-07",
        "cccc3",
    )
    .await;
    insert_tx(
        &pool,
        gid,
        user.id,
        "income",
        100,
        None,
        "2026-03-07",
        "cccc4",
    )
    .await;

    let (status, body) = get(
        &app,
        &cookie,
        &format!("/api/groups/{gid}/reports/summary?from=2026-03-01&to=2026-03-31"),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["expense"], 35_000);
    assert_eq!(body["income"], 100);
    assert_eq!(body["net"], 100 - 35_000);
    let exp = body["expense_by_category"].as_array().unwrap();
    assert_eq!(exp.len(), 2);
    assert!(exp[0]["category_id"].is_null());
    assert_eq!(exp[0]["name"], "Tanpa kategori");
    assert_eq!(exp[0]["icon"], "❔");
    assert_eq!(exp[0]["color"], "#94a3b8");
    assert_eq!(exp[0]["total"], 25_000);
    assert_eq!(exp[1]["category_id"], cat);
    assert_eq!(exp[1]["total"], 10_000);
    assert_eq!(body["income_by_category"].as_array().unwrap().len(), 1);
}

#[sqlx::test(migrations = "./migrations")]
async fn missing_range_422(pool: PgPool) {
    let app = TestApp::new(pool).await;
    let (user, cookie) = app.login(1, "Anto").await;
    let gid = user.active_group_id;
    for path in [
        format!("/api/groups/{gid}/reports/overview"),
        format!("/api/groups/{gid}/reports/summary?from=2026-03-01"),
        format!("/api/groups/{gid}/reports/daily?kind=expense&to=2026-03-01"),
    ] {
        let (status, body) = get(&app, &cookie, &path).await;
        assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY, "{path}");
        assert_eq!(body["error"], "validation");
    }
}

#[sqlx::test(migrations = "./migrations")]
async fn invalid_range_422(pool: PgPool) {
    let app = TestApp::new(pool).await;
    let (user, cookie) = app.login(1, "Anto").await;
    let gid = user.active_group_id;
    for path in [
        format!("/api/groups/{gid}/reports/overview?from=2026-03-02&to=2026-03-01"),
        format!("/api/groups/{gid}/reports/summary?from=2026-03-02&to=2026-03-01"),
        format!("/api/groups/{gid}/reports/daily?kind=expense&from=2026-03-02&to=2026-03-01"),
        // 367 days inclusive
        format!("/api/groups/{gid}/reports/daily?kind=expense&from=2026-01-01&to=2027-01-02"),
    ] {
        let (status, body) = get(&app, &cookie, &path).await;
        assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY, "{path}");
        assert_eq!(body["message"], "Rentang tanggal tidak valid.");
    }
    // 366 days inclusive is fine
    let (status, body) = get(
        &app,
        &cookie,
        &format!("/api/groups/{gid}/reports/daily?kind=expense&from=2026-01-01&to=2027-01-01"),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body.as_array().unwrap().len(), 366);
}

#[sqlx::test(migrations = "./migrations")]
async fn non_member_404(pool: PgPool) {
    let app = TestApp::new(pool).await;
    let (a, _) = app.login(1, "Anto").await;
    let (_, cookie_b) = app.login(2, "Budi").await;
    let gid = a.active_group_id;
    for path in [
        format!("/api/groups/{gid}/reports/overview?from=2026-03-01&to=2026-03-31"),
        format!("/api/groups/{gid}/reports/summary?from=2026-03-01&to=2026-03-31"),
        format!("/api/groups/{gid}/reports/daily?kind=income&from=2026-03-01&to=2026-03-31"),
    ] {
        let (status, _) = get(&app, &cookie_b, &path).await;
        assert_eq!(status, StatusCode::NOT_FOUND, "{path}");
    }
}

#[sqlx::test(migrations = "./migrations")]
async fn recent_is_five_newest_first(pool: PgPool) {
    let app = TestApp::new(pool.clone()).await;
    let (user, cookie) = app.login(1, "Anto").await;
    let gid = user.active_group_id;
    for (i, date) in [
        "2026-03-03",
        "2026-03-01",
        "2026-03-07",
        "2026-03-05",
        "2026-03-02",
        "2026-03-06",
        "2026-03-04",
    ]
    .iter()
    .enumerate()
    {
        insert_tx(
            &pool,
            gid,
            user.id,
            "expense",
            1_000,
            None,
            date,
            &format!("rec{i}"),
        )
        .await;
    }
    let (status, body) = get(
        &app,
        &cookie,
        &format!("/api/groups/{gid}/reports/overview?from=2026-03-01&to=2026-03-02"),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    let dates: Vec<&str> = body["recent"]
        .as_array()
        .unwrap()
        .iter()
        .map(|t| t["occurred_on"].as_str().unwrap())
        .collect();
    assert_eq!(
        dates,
        vec![
            "2026-03-07",
            "2026-03-06",
            "2026-03-05",
            "2026-03-04",
            "2026-03-03"
        ]
    );
}

#[sqlx::test(migrations = "./migrations")]
async fn other_group_data_is_isolated(pool: PgPool) {
    let app = TestApp::new(pool.clone()).await;
    let (a, cookie_a) = app.login(1, "Anto").await;
    let (b, _) = app.login(2, "Budi").await;
    let (ga, gb) = (a.active_group_id, b.active_group_id);
    let cat_a = category_id(&pool, ga, "expense").await;
    insert_tx(
        &pool,
        ga,
        a.id,
        "income",
        1_000,
        None,
        "2026-03-02",
        "isoa1",
    )
    .await;
    insert_tx(
        &pool,
        ga,
        a.id,
        "expense",
        400,
        Some(cat_a),
        "2026-03-02",
        "isoa2",
    )
    .await;

    let q = "from=2026-03-01&to=2026-03-03";
    let paths = [
        format!("/api/groups/{ga}/reports/overview?{q}"),
        format!("/api/groups/{ga}/reports/summary?{q}"),
        format!("/api/groups/{ga}/reports/daily?kind=expense&{q}"),
    ];
    let mut before = Vec::new();
    for p in &paths {
        before.push(get(&app, &cookie_a, p).await.1);
    }

    let cat_b = category_id(&pool, gb, "expense").await;
    insert_tx(
        &pool,
        gb,
        b.id,
        "income",
        9_000,
        None,
        "2026-03-02",
        "isob1",
    )
    .await;
    insert_tx(
        &pool,
        gb,
        b.id,
        "expense",
        7_000,
        Some(cat_b),
        "2026-03-02",
        "isob2",
    )
    .await;
    insert_tx(
        &pool,
        gb,
        b.id,
        "expense",
        3_000,
        None,
        "2026-03-02",
        "isob3",
    )
    .await;

    for (p, old) in paths.iter().zip(before) {
        let (status, now) = get(&app, &cookie_a, p).await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(now, old, "{p}");
    }
}

mod common;

use axum::http::{Method, StatusCode};
use chrono::{TimeZone, Utc};
use common::{tg_text_at, TestApp};
use serde_json::{json, Value};
use sqlx::PgPool;

const TG: i64 = 5151;

struct Ctx {
    gid: i64,
    cookie: String,
    cash: i64,
    bca: i64,
    jago: i64,
}

async fn setup(app: &TestApp) -> Ctx {
    app.set_now(Utc.with_ymd_and_hms(2026, 12, 15, 3, 0, 0).unwrap());
    let (user, cookie) = app.login(TG, "Budi").await;
    let gid = user.active_group_id;
    let mut ids = Vec::new();
    for (name, kind, start) in [("BCA", "bank", 5_000_000), ("Jago Liburan", "bank", 0)] {
        let (s, w) = app
            .request(
                Method::POST,
                &format!("/api/groups/{gid}/wallets"),
                Some(json!({"name": name, "kind": kind, "initial_balance": start})),
                Some(&cookie),
            )
            .await;
        assert_eq!(s, StatusCode::CREATED);
        ids.push(w["id"].as_i64().unwrap());
    }
    let cash = wallets(app, gid, &cookie)
        .await
        .into_iter()
        .find(|w| w["is_default"] == true)
        .unwrap()["id"]
        .as_i64()
        .unwrap();
    Ctx {
        gid,
        cookie,
        cash,
        bca: ids[0],
        jago: ids[1],
    }
}

async fn wallets(app: &TestApp, gid: i64, cookie: &str) -> Vec<Value> {
    let (_, list) = app
        .request(
            Method::GET,
            &format!("/api/groups/{gid}/wallets"),
            None,
            Some(cookie),
        )
        .await;
    list.as_array().unwrap().clone()
}

async fn wallet(app: &TestApp, c: &Ctx, id: i64) -> Value {
    wallets(app, c.gid, &c.cookie)
        .await
        .into_iter()
        .find(|w| w["id"] == id)
        .unwrap()
}

async fn goal(app: &TestApp, c: &Ctx, body: Value) -> (StatusCode, Value) {
    app.request(
        Method::POST,
        &format!("/api/groups/{}/goals", c.gid),
        Some(body),
        Some(&c.cookie),
    )
    .await
}

async fn entry(app: &TestApp, c: &Ctx, gid_goal: i64, body: Value) -> (StatusCode, Value) {
    app.request(
        Method::POST,
        &format!("/api/groups/{}/goals/{gid_goal}/entries", c.gid),
        Some(body),
        Some(&c.cookie),
    )
    .await
}

#[sqlx::test(migrations = "./migrations")]
async fn earmarked_goal_reserves_money_in_its_wallet(pool: PgPool) {
    let app = TestApp::new(pool).await;
    let c = setup(&app).await;
    let (s, g) = goal(
        &app,
        &c,
        json!({"name": "Dana darurat", "target_amount": 3000000,
               "wallet_id": c.bca, "wallet_mode": "earmark"}),
    )
    .await;
    assert_eq!(s, StatusCode::CREATED, "{g}");
    assert_eq!(g["wallet"]["name"], "BCA");
    assert_eq!(g["wallet_mode"], "earmark");
    let id = g["id"].as_i64().unwrap();

    let (s, g) = entry(&app, &c, id, json!({"amount": 2000000})).await;
    assert_eq!(s, StatusCode::CREATED);
    assert_eq!(g["saved_amount"], 2_000_000);

    // No money moved; BCA shows Rp2jt reserved.
    let bca = wallet(&app, &c, c.bca).await;
    assert_eq!(bca["balance"], 5_000_000);
    assert_eq!(bca["reserved"], 2_000_000);
    assert_eq!(bca["savings_goal"], Value::Null);

    // "Boleh beli" only counts the free Rp3jt.
    let (_, a) = app
        .request(
            Method::GET,
            &format!("/api/groups/{}/afford?amount=100000", c.gid),
            None,
            Some(&c.cookie),
        )
        .await;
    assert_eq!(a["savings_locked"], 2_000_000);
    assert_eq!(a["free_before"], 3_000_000);

    // Deleting BCA moves the earmark to the main wallet.
    let (s, _) = app
        .request(
            Method::DELETE,
            &format!("/api/groups/{}/wallets/{}", c.gid, c.bca),
            None,
            Some(&c.cookie),
        )
        .await;
    assert_eq!(s, StatusCode::NO_CONTENT);
    let cash = wallet(&app, &c, c.cash).await;
    assert_eq!(cash["reserved"], 2_000_000);
}

#[sqlx::test(migrations = "./migrations")]
async fn dedicated_goal_moves_money_by_transfer(pool: PgPool) {
    let app = TestApp::new(pool).await;
    let c = setup(&app).await;
    let (s, g) = goal(
        &app,
        &c,
        json!({"name": "Liburan", "target_amount": 4000000,
               "wallet_id": c.jago, "wallet_mode": "dedicated"}),
    )
    .await;
    assert_eq!(s, StatusCode::CREATED, "{g}");
    assert_eq!(g["saved_amount"], 0);
    let id = g["id"].as_i64().unwrap();

    // From BCA into the savings wallet.
    let (s, g) = entry(&app, &c, id, json!({"amount": 1500000, "wallet_id": c.bca})).await;
    assert_eq!(s, StatusCode::CREATED, "{g}");
    assert_eq!(g["saved_amount"], 1_500_000);
    assert_eq!(wallet(&app, &c, c.bca).await["balance"], 3_500_000);
    let jago = wallet(&app, &c, c.jago).await;
    assert_eq!(jago["balance"], 1_500_000);
    assert_eq!(jago["savings_goal"], "Liburan");

    let (_, list) = app
        .request(
            Method::GET,
            &format!("/api/groups/{}/transfers", c.gid),
            None,
            Some(&c.cookie),
        )
        .await;
    assert_eq!(list[0]["note"], "Nabung: Liburan");

    // A transfer straight into the wallet counts too (saved = wallet balance).
    let (s, _) = app
        .request(
            Method::POST,
            &format!("/api/groups/{}/transfers", c.gid),
            Some(
                json!({"from_wallet_id": c.bca, "to_wallet_id": c.jago, "amount": 500000,
                        "occurred_on": "2026-12-15"}),
            ),
            Some(&c.cookie),
        )
        .await;
    assert_eq!(s, StatusCode::CREATED);
    let (_, g) = app
        .request(
            Method::GET,
            &format!("/api/groups/{}/goals", c.gid),
            None,
            Some(&c.cookie),
        )
        .await;
    assert_eq!(g[0]["saved_amount"], 2_000_000);

    // Withdraw to the main wallet (default), too much, and to itself.
    let (s, g) = entry(&app, &c, id, json!({"amount": -300000})).await;
    assert_eq!(s, StatusCode::CREATED);
    assert_eq!(g["saved_amount"], 1_700_000);
    assert_eq!(wallet(&app, &c, c.cash).await["balance"], 300_000);
    let (s, _) = entry(&app, &c, id, json!({"amount": -9000000})).await;
    assert_eq!(s, StatusCode::UNPROCESSABLE_ENTITY);
    let (s, _) = entry(&app, &c, id, json!({"amount": 1000, "wallet_id": c.jago})).await;
    assert_eq!(s, StatusCode::UNPROCESSABLE_ENTITY);

    // Deleting the entry deletes its transfer: the money goes back.
    let (_, entries) = app
        .request(
            Method::GET,
            &format!("/api/groups/{}/goals/{id}/entries", c.gid),
            None,
            Some(&c.cookie),
        )
        .await;
    let withdrawal = entries[0]["id"].as_i64().unwrap();
    assert!(entries[0]["transfer_id"].is_i64());
    let (s, g) = app
        .request(
            Method::DELETE,
            &format!("/api/groups/{}/goals/{id}/entries/{withdrawal}", c.gid),
            None,
            Some(&c.cookie),
        )
        .await;
    assert_eq!(s, StatusCode::OK);
    assert_eq!(g["saved_amount"], 2_000_000);
    assert_eq!(wallet(&app, &c, c.cash).await["balance"], 0);

    // The savings wallet is all savings for "boleh beli".
    let (_, a) = app
        .request(
            Method::GET,
            &format!("/api/groups/{}/afford?amount=100000", c.gid),
            None,
            Some(&c.cookie),
        )
        .await;
    assert_eq!(a["savings_locked"], 2_000_000);

    // It can't be deleted while it holds the goal.
    let (s, _) = app
        .request(
            Method::DELETE,
            &format!("/api/groups/{}/wallets/{}", c.gid, c.jago),
            None,
            Some(&c.cookie),
        )
        .await;
    assert_eq!(s, StatusCode::UNPROCESSABLE_ENTITY);
}

#[sqlx::test(migrations = "./migrations")]
async fn wallet_rules(pool: PgPool) {
    let app = TestApp::new(pool).await;
    let c = setup(&app).await;
    let cases = [
        // Main wallet can't be dedicated.
        json!({"name": "A", "target_amount": 1, "wallet_id": c.cash, "wallet_mode": "dedicated"}),
        // Mode without wallet, and the other way round.
        json!({"name": "B", "target_amount": 1, "wallet_mode": "earmark"}),
        json!({"name": "C", "target_amount": 1, "wallet_id": c.bca}),
    ];
    for body in cases {
        let (s, _) = goal(&app, &c, body).await;
        assert_eq!(s, StatusCode::UNPROCESSABLE_ENTITY);
    }
    let (s, _) = goal(
        &app,
        &c,
        json!({"name": "D", "target_amount": 1, "wallet_id": c.jago, "wallet_mode": "dedicated"}),
    )
    .await;
    assert_eq!(s, StatusCode::CREATED);
    // One goal per dedicated wallet; no earmarks inside it either.
    for mode in ["dedicated", "earmark"] {
        let (s, _) = goal(
            &app,
            &c,
            json!({"name": format!("E {mode}"), "target_amount": 1, "wallet_id": c.jago,
                   "wallet_mode": mode}),
        )
        .await;
        assert_eq!(s, StatusCode::UNPROCESSABLE_ENTITY);
    }
}

#[sqlx::test(migrations = "./migrations")]
async fn bot_saves_into_a_dedicated_wallet(pool: PgPool) {
    let app = TestApp::new(pool).await;
    let c = setup(&app).await;
    let (s, _) = goal(
        &app,
        &c,
        json!({"name": "Liburan", "target_amount": 4000000,
               "wallet_id": c.jago, "wallet_mode": "dedicated"}),
    )
    .await;
    assert_eq!(s, StatusCode::CREATED);
    let at = Utc.with_ymd_and_hms(2026, 12, 15, 3, 0, 0).unwrap();
    app.send_update(tg_text_at(2, TG, "/nabung liburan 1jt dari bca", at))
        .await;
    let sent = app.bot.take();
    assert_eq!(sent.len(), 1);
    assert!(sent[0].text.contains("Rp1.000.000"), "{}", sent[0].text);
    assert_eq!(wallet(&app, &c, c.bca).await["balance"], 4_000_000);
    assert_eq!(wallet(&app, &c, c.jago).await["balance"], 1_000_000);
}

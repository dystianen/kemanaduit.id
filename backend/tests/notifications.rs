mod common;

use axum::http::{Method, StatusCode};
use chrono::{TimeZone, Utc};
use common::TestApp;
use serde_json::{json, Value};
use sqlx::PgPool;

/// 15 Dec 2026, 10:00 WIB.
fn now() -> chrono::DateTime<Utc> {
    Utc.with_ymd_and_hms(2026, 12, 15, 3, 0, 0).unwrap()
}

async fn bell(app: &TestApp, gid: i64, cookie: &str) -> Value {
    let (s, v) = app
        .request(
            Method::GET,
            &format!("/api/groups/{gid}/notifications"),
            None,
            Some(cookie),
        )
        .await;
    assert_eq!(s, StatusCode::OK, "{v}");
    v
}

#[sqlx::test(migrations = "./migrations")]
async fn the_bell_lists_what_needs_attention_and_remembers_what_was_read(pool: PgPool) {
    let app = TestApp::new(pool).await;
    app.set_now(now());
    let (user, cookie) = app.login(7171, "Budi").await;
    let gid = user.active_group_id;

    assert_eq!(bell(&app, gid, &cookie).await["unread"], 0);

    let (_, cats) = app
        .request(
            Method::GET,
            &format!("/api/groups/{gid}/categories"),
            None,
            Some(&cookie),
        )
        .await;
    let belanja = cats
        .as_array()
        .unwrap()
        .iter()
        .find(|c| c["name"] == "Belanja")
        .unwrap()["id"]
        .as_i64()
        .unwrap();
    let (s, _) = app
        .request(
            Method::PUT,
            &format!("/api/groups/{gid}/categories/{belanja}/budget"),
            Some(json!({"amount": 100000})),
            Some(&cookie),
        )
        .await;
    assert_eq!(s, StatusCode::OK);
    let (s, _) = app
        .request(
            Method::POST,
            &format!("/api/groups/{gid}/transactions"),
            Some(json!({"kind": "expense", "amount": 90000, "note": "baju",
                        "category_id": belanja, "occurred_on": "2026-12-10"})),
            Some(&cookie),
        )
        .await;
    assert_eq!(s, StatusCode::CREATED);
    let (s, d) = app
        .request(
            Method::POST,
            &format!("/api/groups/{gid}/debts"),
            Some(
                json!({"direction": "borrowed", "person": "Citra", "amount": 50000,
                        "due_on": "2026-12-14"}),
            ),
            Some(&cookie),
        )
        .await;
    assert_eq!(s, StatusCode::CREATED, "{d}");

    let v = bell(&app, gid, &cookie).await;
    assert_eq!(v["unread"], 2, "{v}");
    let items = v["items"].as_array().unwrap();
    assert_eq!(items[0]["kind"], "debt");
    assert_eq!(items[0]["urgent"], true);
    assert_eq!(items[0]["days"], -1);
    assert_eq!(items[0]["direction"], "borrowed");
    assert_eq!(items[0]["name"], "Citra");
    assert_eq!(items[1]["kind"], "budget_warn");
    assert_eq!(items[1]["amount"], 90000);
    assert_eq!(items[1]["limit"], 100000);

    let key = items[1]["key"].as_str().unwrap().to_string();
    let (s, _) = app
        .request(
            Method::POST,
            "/api/notifications/read",
            Some(json!({"keys": [key]})),
            Some(&cookie),
        )
        .await;
    assert_eq!(s, StatusCode::NO_CONTENT);
    let v = bell(&app, gid, &cookie).await;
    assert_eq!(v["unread"], 1);
    assert_eq!(v["items"][1]["read"], true);

    // Going over the budget is news again.
    app.request(
        Method::POST,
        &format!("/api/groups/{gid}/transactions"),
        Some(json!({"kind": "expense", "amount": 20000, "note": "kaos",
                    "category_id": belanja, "occurred_on": "2026-12-15"})),
        Some(&cookie),
    )
    .await;
    let v = bell(&app, gid, &cookie).await;
    assert_eq!(v["unread"], 2);
    let budget = v["items"]
        .as_array()
        .unwrap()
        .iter()
        .find(|n| n["kind"] == "budget_over")
        .unwrap();
    assert_eq!(budget["read"], false);

    // Other people's groups stay private.
    let (_, other) = app.login(7272, "Ani").await;
    let (s, _) = app
        .request(
            Method::GET,
            &format!("/api/groups/{gid}/notifications"),
            None,
            Some(&other),
        )
        .await;
    assert_eq!(s, StatusCode::NOT_FOUND);

    let (s, _) = app
        .request(
            Method::POST,
            "/api/notifications/read",
            Some(json!({"keys": [""]})),
            Some(&cookie),
        )
        .await;
    assert_eq!(s, StatusCode::UNPROCESSABLE_ENTITY);
}

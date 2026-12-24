mod common;

use std::io::Cursor;

use axum::http::{Method, StatusCode};
use calamine::{open_workbook_from_rs, Data, Reader, Xlsx};
use common::{tg_text, TestApp};
use serde_json::{json, Value};
use sqlx::PgPool;

const TG: i64 = 7272;

async fn wallet(app: &TestApp, cookie: &str, gid: i64, name: &str, kind: &str, start: i64) -> i64 {
    let (s, w) = app
        .request(
            Method::POST,
            &format!("/api/groups/{gid}/wallets"),
            Some(json!({"name": name, "kind": kind, "initial_balance": start})),
            Some(cookie),
        )
        .await;
    assert_eq!(s, StatusCode::CREATED, "{w}");
    w["id"].as_i64().unwrap()
}

async fn balances(app: &TestApp, cookie: &str, gid: i64) -> Vec<(String, i64)> {
    let (_, list) = app
        .request(
            Method::GET,
            &format!("/api/groups/{gid}/wallets"),
            None,
            Some(cookie),
        )
        .await;
    list.as_array()
        .unwrap()
        .iter()
        .map(|w| {
            (
                w["name"].as_str().unwrap().to_string(),
                w["balance"].as_i64().unwrap(),
            )
        })
        .collect()
}

fn balance_of(list: &[(String, i64)], name: &str) -> i64 {
    list.iter().find(|(n, _)| n == name).unwrap().1
}

async fn expenses(app: &TestApp, cookie: &str, gid: i64) -> Vec<Value> {
    let (_, page) = app
        .request(
            Method::GET,
            &format!("/api/groups/{gid}/transactions?kind=expense"),
            None,
            Some(cookie),
        )
        .await;
    page["items"].as_array().unwrap().clone()
}

#[sqlx::test(migrations = "./migrations")]
async fn transfer_api_flow(pool: PgPool) {
    let app = TestApp::new(pool).await;
    let (user, cookie) = app.login(TG, "Budi").await;
    let gid = user.active_group_id;
    let bca = wallet(&app, &cookie, gid, "BCA", "bank", 1_000_000).await;
    let gopay = wallet(&app, &cookie, gid, "GoPay", "ewallet", 0).await;
    let base = format!("/api/groups/{gid}/transfers");

    let (s, t) = app
        .request(
            Method::POST,
            &base,
            Some(json!({
                "from_wallet_id": bca, "to_wallet_id": gopay, "amount": 500000,
                "fee": 2500, "note": "isi saldo", "occurred_on": "2026-12-20"
            })),
            Some(&cookie),
        )
        .await;
    assert_eq!(s, StatusCode::CREATED, "{t}");
    assert_eq!(t["from_wallet"]["name"], "BCA");
    assert_eq!(t["to_wallet"]["name"], "GoPay");
    assert_eq!(t["fee"], 2500);
    assert_eq!(t["note"], "isi saldo");
    let id = t["id"].as_i64().unwrap();

    let b = balances(&app, &cookie, gid).await;
    assert_eq!(balance_of(&b, "BCA"), 497_500);
    assert_eq!(balance_of(&b, "GoPay"), 500_000);

    // The fee is a normal expense in Bills; the transfer itself is not.
    let ex = expenses(&app, &cookie, gid).await;
    assert_eq!(ex.len(), 1);
    assert_eq!(ex[0]["amount"], 2500);
    assert_eq!(ex[0]["note"], "Biaya admin transfer");
    assert_eq!(ex[0]["category"]["name"], "Tagihan");
    assert_eq!(ex[0]["wallet"]["name"], "BCA");

    let (s, list) = app.request(Method::GET, &base, None, Some(&cookie)).await;
    assert_eq!(s, StatusCode::OK);
    assert_eq!(list.as_array().unwrap().len(), 1);

    // Same wallet on both sides, zero amount, wallet of another group.
    for body in [
        json!({"from_wallet_id": bca, "to_wallet_id": bca, "amount": 1, "occurred_on": "2026-12-20"}),
        json!({"from_wallet_id": bca, "to_wallet_id": gopay, "amount": 0, "occurred_on": "2026-12-20"}),
        json!({"from_wallet_id": bca, "to_wallet_id": 999999, "amount": 1, "occurred_on": "2026-12-20"}),
    ] {
        let (s, _) = app
            .request(Method::POST, &base, Some(body), Some(&cookie))
            .await;
        assert_eq!(s, StatusCode::UNPROCESSABLE_ENTITY);
    }

    // Edit: bigger amount, no fee any more -> the fee expense is gone.
    let (s, t) = app
        .request(
            Method::PATCH,
            &format!("{base}/{id}"),
            Some(json!({
                "from_wallet_id": bca, "to_wallet_id": gopay, "amount": 600000,
                "fee": 0, "occurred_on": "2026-12-21"
            })),
            Some(&cookie),
        )
        .await;
    assert_eq!(s, StatusCode::OK, "{t}");
    assert_eq!(t["fee"], 0);
    assert!(expenses(&app, &cookie, gid).await.is_empty());
    let b = balances(&app, &cookie, gid).await;
    assert_eq!(balance_of(&b, "BCA"), 400_000);
    assert_eq!(balance_of(&b, "GoPay"), 600_000);

    // Fee back on, then delete: the transfer and its fee both go.
    let (s, _) = app
        .request(
            Method::PATCH,
            &format!("{base}/{id}"),
            Some(json!({
                "from_wallet_id": bca, "to_wallet_id": gopay, "amount": 600000,
                "fee": 6500, "occurred_on": "2026-12-21"
            })),
            Some(&cookie),
        )
        .await;
    assert_eq!(s, StatusCode::OK);
    assert_eq!(expenses(&app, &cookie, gid).await.len(), 1);
    let (s, _) = app
        .request(Method::DELETE, &format!("{base}/{id}"), None, Some(&cookie))
        .await;
    assert_eq!(s, StatusCode::NO_CONTENT);
    assert!(expenses(&app, &cookie, gid).await.is_empty());
    let b = balances(&app, &cookie, gid).await;
    assert_eq!(balance_of(&b, "BCA"), 1_000_000);
    assert_eq!(balance_of(&b, "GoPay"), 0);
    let (s, _) = app
        .request(Method::DELETE, &format!("{base}/{id}"), None, Some(&cookie))
        .await;
    assert_eq!(s, StatusCode::NOT_FOUND);
}

#[sqlx::test(migrations = "./migrations")]
async fn transfers_need_membership(pool: PgPool) {
    let app = TestApp::new(pool).await;
    let (owner, _) = app.login(TG, "Budi").await;
    let (_, other) = app.login(TG + 1, "Ani").await;
    let gid = owner.active_group_id;
    let (s, _) = app
        .request(
            Method::GET,
            &format!("/api/groups/{gid}/transfers"),
            None,
            Some(&other),
        )
        .await;
    assert_eq!(s, StatusCode::NOT_FOUND);
}

#[sqlx::test(migrations = "./migrations")]
async fn deleting_a_wallet_moves_its_transfers(pool: PgPool) {
    let app = TestApp::new(pool).await;
    let (user, cookie) = app.login(TG, "Budi").await;
    let gid = user.active_group_id;
    let bca = wallet(&app, &cookie, gid, "BCA", "bank", 1_000_000).await;
    let gopay = wallet(&app, &cookie, gid, "GoPay", "ewallet", 0).await;
    let (_, list) = app
        .request(
            Method::GET,
            &format!("/api/groups/{gid}/wallets"),
            None,
            Some(&cookie),
        )
        .await;
    let cash = list
        .as_array()
        .unwrap()
        .iter()
        .find(|w| w["is_default"] == true)
        .unwrap()["id"]
        .as_i64()
        .unwrap();
    let base = format!("/api/groups/{gid}/transfers");
    for (from, to, amount) in [(bca, gopay, 300_000), (cash, gopay, 50_000)] {
        let (s, _) = app
            .request(
                Method::POST,
                &base,
                Some(
                    json!({"from_wallet_id": from, "to_wallet_id": to, "amount": amount,
                            "occurred_on": "2026-12-20"}),
                ),
                Some(&cookie),
            )
            .await;
        assert_eq!(s, StatusCode::CREATED);
    }
    let (s, _) = app
        .request(
            Method::DELETE,
            &format!("/api/groups/{gid}/wallets/{gopay}"),
            None,
            Some(&cookie),
        )
        .await;
    assert_eq!(s, StatusCode::NO_CONTENT);
    // BCA -> GoPay becomes BCA -> Tunai; Tunai -> GoPay would be Tunai -> Tunai and is dropped.
    let (_, list) = app.request(Method::GET, &base, None, Some(&cookie)).await;
    let list = list.as_array().unwrap();
    assert_eq!(list.len(), 1);
    assert_eq!(list[0]["to_wallet"]["id"], cash);
    let b = balances(&app, &cookie, gid).await;
    assert_eq!(balance_of(&b, "BCA"), 700_000);
    assert_eq!(balance_of(&b, "Tunai"), 300_000);
}

async fn say(app: &TestApp, id: i64, text: &str) -> String {
    app.send_update(tg_text(id, TG, text)).await;
    let sent = app.bot.take();
    assert_eq!(sent.len(), 1, "one reply to {text}");
    sent[0].text.clone()
}

#[sqlx::test(migrations = "./migrations")]
async fn bot_records_transfers(pool: PgPool) {
    let app = TestApp::new(pool).await;
    let (user, cookie) = app.login(TG, "Budi").await;
    let gid = user.active_group_id;
    wallet(&app, &cookie, gid, "BCA", "bank", 1_000_000).await;
    wallet(&app, &cookie, gid, "GoPay", "ewallet", 0).await;

    let r = say(&app, 2, "tf 200rb dari bca ke gopay admin 2500").await;
    assert!(r.contains("Transfer tercatat"), "{r}");
    assert!(r.contains("BCA → GoPay: Rp200.000"), "{r}");
    assert!(r.contains("Biaya admin: Rp2.500"), "{r}");
    assert!(r.contains("Saldo BCA: Rp797.500"), "{r}");
    assert!(r.contains("Saldo GoPay: Rp200.000"), "{r}");

    let r = say(&app, 3, "tarik tunai 100rb bca").await;
    assert!(r.contains("BCA → Tunai: Rp100.000"), "{r}");

    let r = say(&app, 4, "/transfer 50rb gopay ke bca").await;
    assert!(r.contains("GoPay → BCA: Rp50.000"), "{r}");

    let r = say(&app, 5, "/transfer").await;
    assert!(r.contains("Format: /transfer"), "{r}");
    let r = say(&app, 6, "/transfer 50rb bca ke bca").await;
    assert!(r.contains("harus berbeda"), "{r}");

    // Not a transfer after all: the normal parser records income.
    let r = say(&app, 7, "transfer masuk 500rb").await;
    assert!(!r.contains("Transfer tercatat"), "{r}");
    let (_, page) = app
        .request(
            Method::GET,
            &format!("/api/groups/{gid}/transactions?kind=income"),
            None,
            Some(&cookie),
        )
        .await;
    assert_eq!(page["items"][0]["amount"], 500000);

    let b = balances(&app, &cookie, gid).await;
    assert_eq!(
        balance_of(&b, "BCA"),
        1_000_000 - 200_000 - 2_500 - 100_000 + 50_000
    );
    assert_eq!(balance_of(&b, "GoPay"), 150_000);
    assert_eq!(balance_of(&b, "Tunai"), 600_000);
}

#[sqlx::test(migrations = "./migrations")]
async fn export_has_a_transfer_sheet(pool: PgPool) {
    let app = TestApp::new(pool).await;
    let (user, cookie) = app.login(TG, "Budi").await;
    let gid = user.active_group_id;
    let bca = wallet(&app, &cookie, gid, "BCA", "bank", 1_000_000).await;
    let gopay = wallet(&app, &cookie, gid, "GoPay", "ewallet", 0).await;
    let (s, _) = app
        .request(
            Method::POST,
            &format!("/api/groups/{gid}/transfers"),
            Some(
                json!({"from_wallet_id": bca, "to_wallet_id": gopay, "amount": 250000,
                        "fee": 2500, "note": "=isi", "occurred_on": "2026-12-20"}),
            ),
            Some(&cookie),
        )
        .await;
    assert_eq!(s, StatusCode::CREATED);

    let url = format!("/api/groups/{gid}/transactions/export");
    let (s, _, bytes) = app.get_bytes(&url, &cookie).await;
    assert_eq!(s, StatusCode::OK);
    let mut wb: Xlsx<_> = open_workbook_from_rs(Cursor::new(bytes)).unwrap();
    let r = wb.worksheet_range("Transfer").unwrap();
    assert_eq!(r.get((0, 1)), Some(&Data::String("Dari".into())));
    assert_eq!(r.get((1, 1)), Some(&Data::String("BCA".into())));
    assert_eq!(r.get((1, 2)), Some(&Data::String("GoPay".into())));
    assert_eq!(r.get((1, 3)), Some(&Data::Float(250000.0)));
    assert_eq!(r.get((1, 4)), Some(&Data::Float(2500.0)));
    assert_eq!(r.get((1, 5)), Some(&Data::String("=isi".into())));

    // Narrowed to expenses: no transfer sheet.
    let (_, _, bytes) = app.get_bytes(&format!("{url}?kind=expense"), &cookie).await;
    let wb: Xlsx<_> = open_workbook_from_rs(Cursor::new(bytes)).unwrap();
    assert!(!wb.sheet_names().contains(&"Transfer".to_string()));
}

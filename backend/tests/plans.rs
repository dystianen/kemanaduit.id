mod common;

use axum::http::{Method, StatusCode};
use common::{tg_text, TestApp};
use serde_json::json;
use sqlx::PgPool;

const TG: i64 = 8181;

async fn start(app: &TestApp) {
    app.send_update(tg_text(1, TG, "/start")).await;
    app.bot.take();
}

async fn say(app: &TestApp, id: i64, text: &str) -> String {
    app.send_update(tg_text(id, TG, text)).await;
    let sent = app.bot.take();
    assert_eq!(sent.len(), 1, "one reply to {text}");
    sent[0].text.clone()
}

#[sqlx::test(migrations = "./migrations")]
async fn goals_api_flow(pool: PgPool) {
    let app = TestApp::new(pool).await;
    let (user, cookie) = app.login(TG, "Budi").await;
    let gid = user.active_group_id;
    let base = format!("/api/groups/{gid}/goals");

    let (s, g) = app
        .request(
            Method::POST,
            &base,
            Some(json!({"name": "Liburan", "target_amount": 1000000, "deadline": "2027-06-01"})),
            Some(&cookie),
        )
        .await;
    assert_eq!(s, StatusCode::CREATED, "{g}");
    assert_eq!(g["saved_amount"], 0);
    assert_eq!(g["icon"], "🎯");
    let id = g["id"].as_i64().unwrap();

    let (s, _) = app
        .request(
            Method::POST,
            &base,
            Some(json!({"name": "liburan", "target_amount": 5})),
            Some(&cookie),
        )
        .await;
    assert_eq!(s, StatusCode::UNPROCESSABLE_ENTITY, "duplicate name");
    let (s, _) = app
        .request(
            Method::POST,
            &base,
            Some(json!({"name": "X", "target_amount": 0})),
            Some(&cookie),
        )
        .await;
    assert_eq!(s, StatusCode::UNPROCESSABLE_ENTITY);

    let entries = format!("{base}/{id}/entries");
    let (s, g) = app
        .request(
            Method::POST,
            &entries,
            Some(json!({"amount": 400000, "note": "bonus"})),
            Some(&cookie),
        )
        .await;
    assert_eq!(s, StatusCode::CREATED);
    assert_eq!(g["saved_amount"], 400000);
    let (s, _) = app
        .request(
            Method::POST,
            &entries,
            Some(json!({"amount": -500000})),
            Some(&cookie),
        )
        .await;
    assert_eq!(
        s,
        StatusCode::UNPROCESSABLE_ENTITY,
        "cannot withdraw more than saved"
    );
    let (_, g) = app
        .request(
            Method::POST,
            &entries,
            Some(json!({"amount": -100000})),
            Some(&cookie),
        )
        .await;
    assert_eq!(g["saved_amount"], 300000);

    let (s, list) = app
        .request(Method::GET, &entries, None, Some(&cookie))
        .await;
    assert_eq!(s, StatusCode::OK);
    assert_eq!(list.as_array().unwrap().len(), 2);
    assert_eq!(list[0]["amount"], -100000);
    // Removing the deposit would leave -100000: refused.
    let deposit = list[1]["id"].as_i64().unwrap();
    let (s, _) = app
        .request(
            Method::DELETE,
            &format!("{entries}/{deposit}"),
            None,
            Some(&cookie),
        )
        .await;
    assert_eq!(s, StatusCode::UNPROCESSABLE_ENTITY);
    let withdrawal = list[0]["id"].as_i64().unwrap();
    let (s, g) = app
        .request(
            Method::DELETE,
            &format!("{entries}/{withdrawal}"),
            None,
            Some(&cookie),
        )
        .await;
    assert_eq!(s, StatusCode::OK);
    assert_eq!(g["saved_amount"], 400000);

    let (s, g) = app
        .request(
            Method::PATCH,
            &format!("{base}/{id}"),
            Some(json!({"name": "Bali", "icon": "🏝️", "target_amount": 2000000, "deadline": null})),
            Some(&cookie),
        )
        .await;
    assert_eq!(s, StatusCode::OK);
    assert_eq!(g["name"], "Bali");
    assert!(g["deadline"].is_null());

    // Outsiders see nothing.
    let (_, other) = app.login(TG + 1, "Lain").await;
    let (s, _) = app.request(Method::GET, &base, None, Some(&other)).await;
    assert_eq!(s, StatusCode::NOT_FOUND);

    let (s, _) = app
        .request(Method::DELETE, &format!("{base}/{id}"), None, Some(&cookie))
        .await;
    assert_eq!(s, StatusCode::NO_CONTENT);
    let (_, list) = app.request(Method::GET, &base, None, Some(&cookie)).await;
    assert_eq!(list, json!([]));
}

#[sqlx::test(migrations = "./migrations")]
async fn debts_api_flow(pool: PgPool) {
    let app = TestApp::new(pool).await;
    let (user, cookie) = app.login(TG, "Budi").await;
    let base = format!("/api/groups/{}/debts", user.active_group_id);

    let (s, d) = app
        .request(
            Method::POST,
            &base,
            Some(json!({"direction": "lent", "person": "Andi", "amount": 300000, "note": "makan"})),
            Some(&cookie),
        )
        .await;
    assert_eq!(s, StatusCode::CREATED, "{d}");
    assert_eq!(d["remaining"], 300000);
    assert_eq!(d["settled"], false);
    let id = d["id"].as_i64().unwrap();
    app.request(
        Method::POST,
        &base,
        Some(json!({"direction": "borrowed", "person": "Citra", "amount": 50000})),
        Some(&cookie),
    )
    .await;

    let pay = format!("{base}/{id}/payments");
    let (s, d) = app
        .request(
            Method::POST,
            &pay,
            Some(json!({"amount": 100000})),
            Some(&cookie),
        )
        .await;
    assert_eq!(s, StatusCode::CREATED);
    assert_eq!(d["remaining"], 200000);
    assert_eq!(d["payments"].as_array().unwrap().len(), 1);
    let (s, _) = app
        .request(
            Method::POST,
            &pay,
            Some(json!({"amount": 999999})),
            Some(&cookie),
        )
        .await;
    assert_eq!(s, StatusCode::UNPROCESSABLE_ENTITY);

    let (_, list) = app.request(Method::GET, &base, None, Some(&cookie)).await;
    assert_eq!(list["totals"]["owed_to_you"], 200000);
    assert_eq!(list["totals"]["you_owe"], 50000);

    // Amount cannot go below what's paid.
    let (s, _) = app
        .request(
            Method::PATCH,
            &format!("{base}/{id}"),
            Some(json!({"direction": "lent", "person": "Andi", "amount": 50000})),
            Some(&cookie),
        )
        .await;
    assert_eq!(s, StatusCode::UNPROCESSABLE_ENTITY);

    // Settle the rest (no amount).
    let (_, d) = app
        .request(Method::POST, &pay, Some(json!({})), Some(&cookie))
        .await;
    assert_eq!(d["settled"], true);
    let (s, _) = app
        .request(Method::POST, &pay, Some(json!({})), Some(&cookie))
        .await;
    assert_eq!(s, StatusCode::UNPROCESSABLE_ENTITY, "already settled");

    // Undo a payment reopens it.
    let pid = d["payments"][1]["id"].as_i64().unwrap();
    let (s, d) = app
        .request(Method::DELETE, &format!("{pay}/{pid}"), None, Some(&cookie))
        .await;
    assert_eq!(s, StatusCode::OK);
    assert_eq!(d["settled"], false);

    // Settled items come after open ones.
    let (_, list) = app.request(Method::GET, &base, None, Some(&cookie)).await;
    assert_eq!(list["items"].as_array().unwrap().len(), 2);

    let (s, _) = app
        .request(Method::DELETE, &format!("{base}/{id}"), None, Some(&cookie))
        .await;
    assert_eq!(s, StatusCode::NO_CONTENT);
}

#[sqlx::test(migrations = "./migrations")]
async fn bot_goals(pool: PgPool) {
    let app = TestApp::new(pool).await;
    start(&app).await;

    assert!(say(&app, 2, "/target")
        .await
        .starts_with("Belum ada target"));
    assert!(say(&app, 3, "/target liburan bali 1jt")
        .await
        .starts_with("🎯 Target \"liburan bali\" dibuat: Rp1.000.000."));
    assert_eq!(
        say(&app, 4, "/nabung liburan bali 600rb").await,
        "💰 Rp600.000 masuk ke \"liburan bali\".\nTerkumpul Rp600.000 dari Rp1.000.000 (60%).\n\n✨ +17 XP · 🔥 1 hari"
    );
    assert!(say(&app, 5, "/nabung Liburan Bali 400rb")
        .await
        .ends_with("🎉 Selamat! Target \"liburan bali\" tercapai!"));
    assert!(say(&app, 6, "/ambil liburan bali 2jt")
        .await
        .contains("melebihi"));
    assert!(say(&app, 7, "/ambil liburan bali 100rb")
        .await
        .starts_with("↩️ Rp100.000 diambil"));
    assert!(say(&app, 8, "/nabung mobil 100rb")
        .await
        .starts_with("Target \"mobil\" tidak ditemukan"));
    assert!(say(&app, 9, "/nabung liburan").await.starts_with("Format"));
    assert!(say(&app, 10, "/target liburan bali 2jt")
        .await
        .starts_with("✅ Target \"liburan bali\" diubah ke Rp2.000.000."));
    let list = say(&app, 11, "/target").await;
    assert!(list.contains("Rp900.000 / Rp2.000.000 (45%)"), "{list}");
}

#[sqlx::test(migrations = "./migrations")]
async fn bot_debts(pool: PgPool) {
    let app = TestApp::new(pool).await;
    start(&app).await;

    assert!(say(&app, 2, "/hutang")
        .await
        .starts_with("Tidak ada hutang-piutang"));
    assert!(say(&app, 3, "/piutang andi 100rb makan siang")
        .await
        .starts_with(
            "📒 Dicatat: andi pinjam Rp100.000 ke kamu.\nTotal piutang ke andi: Rp100.000."
        ));
    let t = say(&app, 4, "/piutang Andi 50rb").await;
    assert!(t.contains("Total piutang ke Andi: Rp150.000"), "{t}");
    assert!(say(&app, 5, "/hutang budi 75rb")
        .await
        .starts_with("📒 Dicatat: kamu pinjam Rp75.000 ke budi."));

    let list = say(&app, 6, "/hutang").await;
    assert!(
        list.contains("Piutang (orang lain ke kamu): Rp150.000"),
        "{list}"
    );
    assert!(list.contains("• andi: Rp100.000 (makan siang)"), "{list}");
    assert!(
        list.contains("Hutang (kamu ke orang lain): Rp75.000"),
        "{list}"
    );

    // 120rb spreads over both debts with andi, oldest first.
    assert_eq!(
        say(&app, 7, "/bayar andi 120rb").await,
        "✅ Pembayaran Rp120.000 dengan andi dicatat. Sisa: Rp30.000.\n💼 Tercatat di kantong Tunai."
    );
    assert!(say(&app, 8, "/bayar andi 1jt")
        .await
        .contains("cuma Rp30.000"));
    assert!(say(&app, 9, "/bayar andi").await.starts_with("🎉 Lunas!"));
    assert!(say(&app, 10, "/bayar andi")
        .await
        .starts_with("Tidak ada hutang-piutang yang belum lunas"));
    assert!(say(&app, 11, "/bayar").await.starts_with("Format"));
    assert!(say(&app, 12, "/piutang andi").await.starts_with("Format"));
}

async fn balance(app: &TestApp, cookie: &str, gid: i64, name: &str) -> i64 {
    let (_, ws) = app
        .request(
            Method::GET,
            &format!("/api/groups/{gid}/wallets"),
            None,
            Some(cookie),
        )
        .await;
    ws.as_array()
        .unwrap()
        .iter()
        .find(|w| w["name"] == name)
        .unwrap_or_else(|| panic!("wallet {name}: {ws}"))["balance"]
        .as_i64()
        .unwrap()
}

async fn tx_notes(pool: &PgPool) -> Vec<(String, i64, String)> {
    sqlx::query_as("SELECT kind, amount, note FROM transactions ORDER BY id")
        .fetch_all(pool)
        .await
        .unwrap()
}

#[sqlx::test(migrations = "./migrations")]
async fn debt_payments_move_wallet_money(pool: PgPool) {
    let app = TestApp::new(pool.clone()).await;
    let (user, cookie) = app.login(TG, "Budi").await;
    let gid = user.active_group_id;
    let (_, bca) = app
        .request(
            Method::POST,
            &format!("/api/groups/{gid}/wallets"),
            Some(json!({"name": "BCA", "kind": "bank", "initial_balance": 1000000})),
            Some(&cookie),
        )
        .await;
    let bca = bca["id"].as_i64().unwrap();
    let base = format!("/api/groups/{gid}/debts");

    // Lending 300rb out of BCA is an expense there.
    let (s, d) = app
        .request(
            Method::POST,
            &base,
            Some(
                json!({"direction": "lent", "person": "Andi", "amount": 300000, "wallet_id": bca}),
            ),
            Some(&cookie),
        )
        .await;
    assert_eq!(s, StatusCode::CREATED, "{d}");
    assert_eq!(d["wallet"]["name"], "BCA");
    assert_eq!(balance(&app, &cookie, gid, "BCA").await, 700000);
    let id = d["id"].as_i64().unwrap();
    let pay = format!("{base}/{id}/payments");

    // Andi pays back 100rb into BCA: an income there.
    let (s, d) = app
        .request(
            Method::POST,
            &pay,
            Some(json!({"amount": 100000, "wallet_id": bca})),
            Some(&cookie),
        )
        .await;
    assert_eq!(s, StatusCode::CREATED, "{d}");
    assert_eq!(d["payments"][0]["wallet"]["name"], "BCA");
    assert_eq!(balance(&app, &cookie, gid, "BCA").await, 800000);

    // A payment without a wallet leaves the balances alone.
    let (_, d) = app
        .request(
            Method::POST,
            &pay,
            Some(json!({"amount": 50000})),
            Some(&cookie),
        )
        .await;
    assert!(d["payments"][1]["wallet"].is_null(), "{d}");
    assert_eq!(balance(&app, &cookie, gid, "BCA").await, 800000);

    // An unknown wallet is refused and no payment is left behind.
    let (s, _) = app
        .request(
            Method::POST,
            &pay,
            Some(json!({"amount": 10000, "wallet_id": 999999})),
            Some(&cookie),
        )
        .await;
    assert_eq!(s, StatusCode::UNPROCESSABLE_ENTITY);
    let (_, list) = app.request(Method::GET, &base, None, Some(&cookie)).await;
    assert_eq!(list["items"][0]["payments"].as_array().unwrap().len(), 2);

    let notes = tx_notes(&pool).await;
    assert_eq!(
        notes,
        vec![
            ("expense".into(), 300000, "Pinjamkan ke Andi".into()),
            ("income".into(), 100000, "Cicilan piutang dari Andi".into()),
        ]
    );

    // Editing the amount keeps the opening transaction in step.
    let (s, _) = app
        .request(
            Method::PATCH,
            &format!("{base}/{id}"),
            Some(json!({"direction": "lent", "person": "Andi", "amount": 400000})),
            Some(&cookie),
        )
        .await;
    assert_eq!(s, StatusCode::OK);
    assert_eq!(balance(&app, &cookie, gid, "BCA").await, 700000);

    // Undoing a payment takes its income back out.
    let pid = d["payments"][0]["id"].as_i64().unwrap();
    let (s, _) = app
        .request(Method::DELETE, &format!("{pay}/{pid}"), None, Some(&cookie))
        .await;
    assert_eq!(s, StatusCode::OK);
    assert_eq!(balance(&app, &cookie, gid, "BCA").await, 600000);

    // Deleting the debt removes its transactions too (archived, so they can be restored).
    let (s, _) = app
        .request(Method::DELETE, &format!("{base}/{id}"), None, Some(&cookie))
        .await;
    assert_eq!(s, StatusCode::NO_CONTENT);
    assert_eq!(balance(&app, &cookie, gid, "BCA").await, 1000000);
    assert!(tx_notes(&pool).await.is_empty());
    let archived: i64 = sqlx::query_scalar("SELECT count(*) FROM deleted_transactions")
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(archived, 2);
}

#[sqlx::test(migrations = "./migrations")]
async fn bot_debt_payments_go_to_a_wallet(pool: PgPool) {
    let app = TestApp::new(pool.clone()).await;
    start(&app).await;
    let (user, cookie) = app.login(TG, "Budi").await;
    let gid = user.active_group_id;
    app.request(
        Method::POST,
        &format!("/api/groups/{gid}/wallets"),
        Some(json!({"name": "BCA", "kind": "bank", "initial_balance": 500000})),
        Some(&cookie),
    )
    .await;

    // Naming a wallet on /hutang puts the borrowed money there.
    let t = say(&app, 2, "/hutang citra 200rb bca").await;
    assert!(t.ends_with("💼 Tercatat di kantong BCA."), "{t}");
    assert_eq!(balance(&app, &cookie, gid, "BCA").await, 700000);
    // Without a wallet nothing moves.
    let t = say(&app, 3, "/piutang andi 50rb").await;
    assert!(!t.contains("💼"), "{t}");

    // Paying back goes to the default wallet unless another one is named.
    let t = say(&app, 4, "/bayar citra 50rb").await;
    assert!(t.ends_with("💼 Tercatat di kantong Tunai."), "{t}");
    assert_eq!(balance(&app, &cookie, gid, "Tunai").await, -50000);
    let t = say(&app, 5, "/bayar citra bca").await;
    assert!(t.starts_with("🎉 Lunas!"), "{t}");
    assert!(t.ends_with("💼 Tercatat di kantong BCA."), "{t}");
    assert_eq!(balance(&app, &cookie, gid, "BCA").await, 550000);
    let sources: Vec<String> = sqlx::query_scalar("SELECT DISTINCT source FROM transactions")
        .fetch_all(&pool)
        .await
        .unwrap();
    assert_eq!(sources, vec!["telegram".to_string()]);
}

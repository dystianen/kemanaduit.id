mod common;

use cash_tracker::telegram::client::{InlineButton, SentKind};
use chrono::{NaiveDate, TimeZone, Utc};
use common::{tg_callback, tg_text, tg_text_at, TestApp};
use sqlx::PgPool;

const TG: i64 = 4242;

async fn tx_count(pool: &PgPool) -> i64 {
    sqlx::query_scalar("SELECT count(*) FROM transactions")
        .fetch_one(pool)
        .await
        .unwrap()
}

#[sqlx::test(migrations = "./migrations")]
async fn start_creates_account_with_dashboard_button(pool: PgPool) {
    let app = TestApp::new(pool.clone()).await;
    app.send_update(tg_text(1, TG, "/start")).await;
    let sent = app.bot.take();
    assert_eq!(sent.len(), 1);
    assert!(sent[0]
        .text
        .starts_with("Halo, Tester! 👋\nSelamat datang di Kemanaduit."));
    // Local PUBLIC_URL: Telegram rejects localhost URL buttons, so the link is in the text.
    assert!(sent[0].kb.is_none());
    assert!(sent[0]
        .text
        .contains("Link masuk dashboard (berlaku 10 menit, sekali pakai):\nhttp://localhost:5173/auth/magic?token="));
    app.send_update(tg_text(2, TG, "/start")).await;
    let sent = app.bot.take();
    assert!(sent[0].text.starts_with("Halo lagi, Tester! 👋"));
}

#[sqlx::test(migrations = "./migrations")]
async fn start_with_public_https_url_uses_button(pool: PgPool) {
    let mut config = cash_tracker::config::Config::for_tests("postgres://unused");
    config.public_url = "https://kemanaduit.example.com/".into();
    let app = TestApp::with_config(pool, config).await;
    app.send_update(tg_text(1, TG, "/start")).await;
    let sent = app.bot.take();
    let kb = sent[0].kb.clone().expect("keyboard");
    match &kb[0][0] {
        InlineButton::Url { text, url } => {
            assert_eq!(text, "Buka dashboard");
            assert!(url.starts_with("https://kemanaduit.example.com/auth/magic?token="));
        }
        other => panic!("unexpected button {other:?}"),
    }
    assert!(!sent[0].text.contains("auth/magic"));
}

#[sqlx::test(migrations = "./migrations")]
async fn record_two_items_single_reply(pool: PgPool) {
    let app = TestApp::new(pool.clone()).await;
    app.send_update(tg_text(1, TG, "/start")).await;
    app.bot.take();
    app.send_update(tg_text(2, TG, "kopi 18rb, parkir 5rb"))
        .await;
    let sent = app.bot.take();
    assert_eq!(sent.len(), 1);
    assert!(sent[0].text.contains("✅ 2 transaksi tercatat"));
    assert!(sent[0].text.contains("Rp18.000"));
    assert!(sent[0].text.contains("Pengeluaran hari ini: Rp23.000"));
    let n: i64 = sqlx::query_scalar("SELECT count(*) FROM transactions WHERE source = 'telegram'")
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(n, 2);
}

#[sqlx::test(migrations = "./migrations")]
async fn record_single_has_actions(pool: PgPool) {
    let app = TestApp::new(pool.clone()).await;
    app.send_update(tg_text(1, TG, "/start")).await;
    app.bot.take();
    app.send_update(tg_text(2, TG, "kopi 18rb")).await;
    let sent = app.bot.take();
    assert!(sent[0].text.starts_with("✅ "));
    let kb = sent[0].kb.clone().expect("keyboard");
    assert_eq!(kb[0].len(), 2);
}

#[sqlx::test(migrations = "./migrations")]
async fn record_uses_jakarta_date(pool: PgPool) {
    let app = TestApp::new(pool.clone()).await;
    app.send_update(tg_text(1, TG, "/start")).await;
    app.set_now(Utc.with_ymd_and_hms(2026, 12, 24, 17, 30, 0).unwrap());
    app.send_update(tg_text(2, TG, "kopi 18rb")).await;
    let d: NaiveDate = sqlx::query_scalar("SELECT occurred_on FROM transactions")
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(d, NaiveDate::from_ymd_opt(2026, 12, 25).unwrap());
    app.set_now(Utc.with_ymd_and_hms(2026, 12, 24, 16, 30, 0).unwrap());
    app.send_update(tg_text(3, TG, "kopi 5rb")).await;
    let d: NaiveDate = sqlx::query_scalar("SELECT min(occurred_on) FROM transactions")
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(d, NaiveDate::from_ymd_opt(2026, 12, 24).unwrap());
}

#[sqlx::test(migrations = "./migrations")]
async fn no_amount_help_reply(pool: PgPool) {
    let app = TestApp::new(pool.clone()).await;
    app.send_update(tg_text(1, TG, "/start")).await;
    app.bot.take();
    app.send_update(tg_text(2, TG, "halo apa kabar")).await;
    let sent = app.bot.take();
    assert!(sent[0]
        .text
        .starts_with("Aku belum menemukan nominalnya 🤔"));
    assert_eq!(tx_count(&pool).await, 0);
}

#[sqlx::test(migrations = "./migrations")]
async fn unknown_user_text_asks_start(pool: PgPool) {
    let app = TestApp::new(pool.clone()).await;
    app.send_update(tg_text(1, TG, "kopi 18rb")).await;
    let sent = app.bot.take();
    assert_eq!(
        sent[0].text,
        "Halo! Ketik /start dulu supaya akunmu dibuat."
    );
    assert_eq!(tx_count(&pool).await, 0);
}

#[sqlx::test(migrations = "./migrations")]
async fn help_and_dashboard_and_unknown_command(pool: PgPool) {
    let app = TestApp::new(pool.clone()).await;
    app.send_update(tg_text(1, TG, "/start")).await;
    app.bot.take();
    app.send_update(tg_text(2, TG, "/help")).await;
    let help = app.bot.take()[0].text.clone();
    assert!(help.contains("/dashboard"));
    app.send_update(tg_text(3, TG, "/wat")).await;
    assert_eq!(app.bot.take()[0].text, help);
    app.send_update(tg_text(4, TG, "/dashboard")).await;
    let sent = app.bot.take();
    assert!(sent[0]
        .text
        .starts_with("Ini link untuk membuka dashboard kamu."));
    assert!(sent[0]
        .text
        .contains("Link masuk dashboard (berlaku 10 menit, sekali pakai):\nhttp://localhost:5173/auth/magic?token="));
    assert!(sent[0].kb.is_none());
}

async fn record_one(app: &TestApp) -> i64 {
    app.send_update(tg_text(1, TG, "/start")).await;
    app.send_update(tg_text(2, TG, "kopi 18rb")).await;
    app.bot.take();
    app.send_update(tg_text(3, TG, "makan 10rb")).await;
    app.bot.take();
    sqlx::query_scalar("SELECT id FROM transactions ORDER BY id LIMIT 1")
        .fetch_one(&app.pool)
        .await
        .unwrap()
}

#[sqlx::test(migrations = "./migrations")]
async fn callback_delete(pool: PgPool) {
    let app = TestApp::new(pool.clone()).await;
    let id = record_one(&app).await;
    app.send_update(tg_callback(10, TG, &format!("td:{id}"), 77))
        .await;
    let sent = app.bot.take();
    assert!(sent.iter().any(|s| s.kind == SentKind::Edit
        && s.message_id == 77
        && s.text.starts_with("🗑 Transaksi dihapus")));
    assert!(sent.iter().any(|s| s.kind == SentKind::Answer));
    assert_eq!(tx_count(&pool).await, 1);
}

#[sqlx::test(migrations = "./migrations")]
async fn callback_set_category(pool: PgPool) {
    let app = TestApp::new(pool.clone()).await;
    let id = record_one(&app).await;
    app.send_update(tg_callback(10, TG, &format!("tc:{id}"), 77))
        .await;
    let sent = app.bot.take();
    let edit = sent.iter().find(|s| s.kind == SentKind::Edit).unwrap();
    assert!(edit.kb.as_ref().unwrap().len() > 1);
    let cat: i64 =
        sqlx::query_scalar("SELECT id FROM categories WHERE kind = 'expense' ORDER BY id LIMIT 1")
            .fetch_one(&pool)
            .await
            .unwrap();
    app.send_update(tg_callback(11, TG, &format!("ts:{id}:{cat}"), 77))
        .await;
    let sent = app.bot.take();
    let edit = sent.iter().find(|s| s.kind == SentKind::Edit).unwrap();
    assert!(edit.text.starts_with("✅ "));
    assert!(edit.kb.is_some());
    let got: Option<i64> = sqlx::query_scalar("SELECT category_id FROM transactions WHERE id = $1")
        .bind(id)
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(got, Some(cat));
}

#[sqlx::test(migrations = "./migrations")]
async fn callback_set_income_category_flips_kind(pool: PgPool) {
    let app = TestApp::new(pool.clone()).await;
    let id = record_one(&app).await;
    let cat: i64 = sqlx::query_scalar("SELECT id FROM categories WHERE name = 'Gaji'")
        .fetch_one(&pool)
        .await
        .unwrap();
    app.send_update(tg_callback(11, TG, &format!("ts:{id}:{cat}"), 77))
        .await;
    let sent = app.bot.take();
    assert!(sent.iter().any(|s| s.kind == SentKind::Edit));
    let (kind, got): (String, Option<i64>) =
        sqlx::query_as("SELECT kind, category_id FROM transactions WHERE id = $1")
            .bind(id)
            .fetch_one(&pool)
            .await
            .unwrap();
    assert_eq!((kind.as_str(), got), ("income", Some(cat)));
}

#[sqlx::test(migrations = "./migrations")]
async fn callback_on_tx_of_left_group(pool: PgPool) {
    let app = TestApp::new(pool.clone()).await;
    let (_owner, owner_cookie) = app.login(1, "Owner").await;
    let (member, _) = app.login(TG, "Tester").await;
    let (_, g) = app
        .request(
            axum::http::Method::POST,
            "/api/groups",
            Some(serde_json::json!({"name": "Rumah"})),
            Some(&owner_cookie),
        )
        .await;
    let gid = g["id"].as_i64().unwrap();
    let (_, inv) = app
        .request(
            axum::http::Method::POST,
            &format!("/api/groups/{gid}/invites"),
            Some(serde_json::json!({})),
            Some(&owner_cookie),
        )
        .await;
    let token = inv["token"].as_str().unwrap().to_string();
    cash_tracker::domain::invites::accept(&pool, &token, member.id)
        .await
        .unwrap();
    cash_tracker::domain::users::set_active_group(&pool, member.id, gid)
        .await
        .unwrap();
    app.send_update(tg_text(1, TG, "kopi 18rb")).await;
    app.bot.take();
    let id: i64 = sqlx::query_scalar("SELECT id FROM transactions WHERE group_id = $1")
        .bind(gid)
        .fetch_one(&pool)
        .await
        .unwrap();
    cash_tracker::domain::groups::remove_member(&pool, gid, member.id, member.id)
        .await
        .unwrap();
    app.send_update(tg_callback(2, TG, &format!("td:{id}"), 5))
        .await;
    let sent = app.bot.take();
    assert_eq!(tx_count(&pool).await, 1);
    assert!(sent
        .iter()
        .any(|s| s.kind == SentKind::Answer && s.text == "Transaksi tidak ditemukan"));
}

/// A shared group the Tester never joined, holding one expense tx.
async fn foreign_tx(app: &TestApp) -> (i64, i64) {
    let (owner, cookie) = app.login(1, "Owner").await;
    let (_, g) = app
        .request(
            axum::http::Method::POST,
            "/api/groups",
            Some(serde_json::json!({"name": "Asing"})),
            Some(&cookie),
        )
        .await;
    let gid = g["id"].as_i64().unwrap();
    let tx = cash_tracker::domain::transactions::create(
        &app.pool,
        &cash_tracker::crypto::Crypto::for_tests(),
        gid,
        cash_tracker::domain::transactions::NewTx {
            kind: cash_tracker::domain::types::TxKind::Expense,
            amount: 1000,
            category_id: None,
            wallet_id: None,
            note: "x".into(),
            occurred_on: NaiveDate::from_ymd_opt(2026, 1, 1).unwrap(),
            source: cash_tracker::domain::types::Source::Web,
            created_by: owner.id,
        },
    )
    .await
    .unwrap();
    (gid, tx.id)
}

#[sqlx::test(migrations = "./migrations")]
async fn tc_ts_on_foreign_group_tx_not_found(pool: PgPool) {
    let app = TestApp::new(pool.clone()).await;
    app.send_update(tg_text(1, TG, "/start")).await;
    app.bot.take();
    let (gid, id) = foreign_tx(&app).await;
    let cat: i64 = sqlx::query_scalar(
        "SELECT id FROM categories WHERE group_id = $1 AND kind = 'expense' LIMIT 1",
    )
    .bind(gid)
    .fetch_one(&pool)
    .await
    .unwrap();
    for (n, data) in [format!("tc:{id}"), format!("ts:{id}:{cat}")]
        .iter()
        .enumerate()
    {
        app.send_update(tg_callback(10 + n as i64, TG, data, 5))
            .await;
        let sent = app.bot.take();
        assert!(sent.iter().all(|s| s.kind != SentKind::Edit));
        assert!(sent
            .iter()
            .any(|s| s.kind == SentKind::Answer && s.text == "Transaksi tidak ditemukan"));
    }
    let got: Option<i64> = sqlx::query_scalar("SELECT category_id FROM transactions WHERE id = $1")
        .bind(id)
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(got, None);
}

#[sqlx::test(migrations = "./migrations")]
async fn ts_with_other_group_category_is_invalid(pool: PgPool) {
    let app = TestApp::new(pool.clone()).await;
    let tx_id = record_one(&app).await;
    let (gid, _) = foreign_tx(&app).await;
    let cat: i64 = sqlx::query_scalar(
        "SELECT id FROM categories WHERE group_id = $1 AND kind = 'expense' LIMIT 1",
    )
    .bind(gid)
    .fetch_one(&pool)
    .await
    .unwrap();
    let before: Option<i64> =
        sqlx::query_scalar("SELECT category_id FROM transactions WHERE id = $1")
            .bind(tx_id)
            .fetch_one(&pool)
            .await
            .unwrap();
    app.send_update(tg_callback(10, TG, &format!("ts:{tx_id}:{cat}"), 5))
        .await;
    let sent = app.bot.take();
    assert!(sent.iter().all(|s| s.kind != SentKind::Edit));
    assert!(sent
        .iter()
        .any(|s| s.kind == SentKind::Answer && s.text == "Kategori itu tidak bisa dipakai"));
    let after: Option<i64> =
        sqlx::query_scalar("SELECT category_id FROM transactions WHERE id = $1")
            .bind(tx_id)
            .fetch_one(&pool)
            .await
            .unwrap();
    assert_eq!(before, after);
}

#[sqlx::test(migrations = "./migrations")]
async fn tc_with_no_categories_answers_without_edit(pool: PgPool) {
    let app = TestApp::new(pool.clone()).await;
    let id = record_one(&app).await;
    sqlx::query("DELETE FROM categories")
        .execute(&pool)
        .await
        .unwrap();
    app.send_update(tg_callback(10, TG, &format!("tc:{id}"), 5))
        .await;
    let sent = app.bot.take();
    assert!(sent.iter().all(|s| s.kind != SentKind::Edit));
    assert!(sent
        .iter()
        .any(|s| s.kind == SentKind::Answer
            && s.text == "Belum ada kategori untuk jenis transaksi ini"));
}

#[sqlx::test(migrations = "./migrations")]
async fn backlog_message_is_filed_on_its_own_date(pool: PgPool) {
    let app = TestApp::new(pool.clone()).await;
    app.send_update(tg_text(1, TG, "/start")).await;
    // Delivered today (25 Dec WIB) but sent yesterday (24 Dec WIB).
    app.set_now(Utc.with_ymd_and_hms(2026, 12, 25, 3, 0, 0).unwrap());
    let sent_at = Utc.with_ymd_and_hms(2026, 12, 24, 3, 0, 0).unwrap();
    app.send_update(tg_text_at(2, TG, "kopi 18rb", sent_at))
        .await;
    let d: NaiveDate = sqlx::query_scalar("SELECT occurred_on FROM transactions")
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(d, NaiveDate::from_ymd_opt(2026, 12, 24).unwrap());
}

#[sqlx::test(migrations = "./migrations")]
async fn items_without_amount_are_listed_as_skipped(pool: PgPool) {
    let app = TestApp::new(pool.clone()).await;
    app.send_update(tg_text(1, TG, "/start")).await;
    app.bot.take();
    app.send_update(tg_text(2, TG, "kopi 18rb, parkir, tisu"))
        .await;
    let sent = app.bot.take();
    assert_eq!(sent.len(), 1);
    assert!(sent[0].text.starts_with("✅ "));
    assert!(
        sent[0]
            .text
            .ends_with("\n\n⚠️ Belum dicatat karena tidak ada nominal: parkir, tisu"),
        "{}",
        sent[0].text
    );
    assert_eq!(tx_count(&pool).await, 1);
}

#[sqlx::test(migrations = "./migrations")]
async fn recorded_in_shared_group_names_the_group(pool: PgPool) {
    let app = TestApp::new(pool.clone()).await;
    app.send_update(tg_text(1, TG, "/start")).await;
    app.bot.take();
    app.send_update(tg_text(2, TG, "kopi 18rb")).await;
    let personal = app.bot.take();
    assert!(!personal[0].text.contains("📁"), "{}", personal[0].text);

    let uid: i64 = sqlx::query_scalar("SELECT id FROM users")
        .fetch_one(&pool)
        .await
        .unwrap();
    let g = cash_tracker::domain::groups::create_shared(&pool, uid, "Rumah")
        .await
        .unwrap();
    cash_tracker::domain::users::set_active_group(&pool, uid, g.id)
        .await
        .unwrap();
    app.send_update(tg_text(3, TG, "kopi 18rb")).await;
    let sent = app.bot.take();
    assert!(sent[0].text.starts_with("✅ "));
    assert!(
        sent[0]
            .text
            .starts_with("✅ Pengeluaran tercatat\n📁 Dicatat di grup Rumah\n\n"),
        "{}",
        sent[0].text
    );
}

#[sqlx::test(migrations = "./migrations")]
async fn bare_edit_and_delete_explain_the_code(pool: PgPool) {
    let app = TestApp::new(pool).await;
    app.send_update(tg_text(1, TG, "/start")).await;
    app.bot.take();
    app.send_update(tg_text(2, TG, "/edit")).await;
    assert!(app.bot.take()[0].text.starts_with("Format: /edit KODE"));
    app.send_update(tg_text(3, TG, "/hapus")).await;
    assert!(app.bot.take()[0].text.starts_with("Format: /hapus KODE"));
}

#[sqlx::test(migrations = "./migrations")]
async fn callback_change_wallet(pool: PgPool) {
    let app = TestApp::new(pool.clone()).await;
    let id = record_one(&app).await;

    // Only the default wallet: the bot says so instead of an empty picker.
    app.send_update(tg_callback(10, TG, &format!("tw:{id}"), 77))
        .await;
    let sent = app.bot.take();
    assert!(sent
        .iter()
        .any(|s| s.kind == SentKind::Answer && s.text.starts_with("Baru ada satu kantong")));

    let gid: i64 = sqlx::query_scalar("SELECT group_id FROM transactions WHERE id = $1")
        .bind(id)
        .fetch_one(&pool)
        .await
        .unwrap();
    let bca: i64 = sqlx::query_scalar(
        "INSERT INTO wallets (group_id, name, kind) VALUES ($1, 'BCA', 'bank') RETURNING id",
    )
    .bind(gid)
    .fetch_one(&pool)
    .await
    .unwrap();

    app.send_update(tg_callback(11, TG, &format!("tw:{id}"), 77))
        .await;
    let sent = app.bot.take();
    let edit = sent.iter().find(|s| s.kind == SentKind::Edit).unwrap();
    let kb = edit.kb.as_ref().unwrap();
    assert_eq!(kb.len(), 1, "the current wallet is left out");
    match &kb[0][0] {
        InlineButton::Callback { text, data } => {
            assert_eq!(text, "💼 BCA");
            assert_eq!(data, &format!("tx:{id}:{bca}"));
        }
        other => panic!("{other:?}"),
    }

    app.send_update(tg_callback(12, TG, &format!("tx:{id}:{bca}"), 77))
        .await;
    let sent = app.bot.take();
    let edit = sent.iter().find(|s| s.kind == SentKind::Edit).unwrap();
    assert!(
        edit.text.starts_with("✅ Kantong diperbarui"),
        "{}",
        edit.text
    );
    assert!(edit.text.contains("BCA"), "{}", edit.text);
    let got: i64 = sqlx::query_scalar("SELECT wallet_id FROM transactions WHERE id = $1")
        .bind(id)
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(got, bca);

    // A wallet from another group is refused.
    app.send_update(tg_callback(13, TG, &format!("tx:{id}:999999"), 77))
        .await;
    let sent = app.bot.take();
    assert!(sent
        .iter()
        .any(|s| s.kind == SentKind::Answer && s.text == "Kantong itu sudah tidak ada"));
}

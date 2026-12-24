mod common;

use cash_tracker::{
    domain::{groups, users},
    telegram::{
        callbacks::Callback,
        client::{InlineButton, SentKind},
    },
};
use chrono::{TimeZone, Utc};
use common::{tg_callback, tg_text, TestApp};
use sqlx::PgPool;

const TG: i64 = 4242;
const TG2: i64 = 5151;

async fn start(app: &TestApp, tg: i64) {
    app.send_update(tg_text(tg * 100, tg, "/start")).await;
    app.bot.take();
}

async fn user_id(pool: &PgPool, tg: i64) -> i64 {
    let idx = cash_tracker::crypto::Crypto::for_tests().blind_index("telegram_id", &tg.to_string());
    sqlx::query_scalar("SELECT id FROM users WHERE telegram_id_idx = $1")
        .bind(idx)
        .fetch_one(pool)
        .await
        .unwrap()
}

async fn tx_count(pool: &PgPool) -> i64 {
    sqlx::query_scalar("SELECT count(*) FROM transactions")
        .fetch_one(pool)
        .await
        .unwrap()
}

async fn short_id(pool: &PgPool) -> String {
    sqlx::query_scalar("SELECT short_id FROM transactions ORDER BY id DESC LIMIT 1")
        .fetch_one(pool)
        .await
        .unwrap()
}

#[sqlx::test(migrations = "./migrations")]
async fn saldo_lists_wallets(pool: PgPool) {
    let app = TestApp::new(pool.clone()).await;
    start(&app, TG).await;
    app.send_update(tg_text(1, TG, "kopi 18rb")).await;
    app.send_update(tg_text(2, TG, "+100rb gaji")).await;
    app.bot.take();
    app.send_update(tg_text(3, TG, "/saldo")).await;
    let sent = app.bot.take();
    assert_eq!(sent.len(), 1);
    let gname: String = sqlx::query_scalar("SELECT name FROM groups LIMIT 1")
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(
        sent[0].text,
        format!("👛 Saldo kantong ({gname})\n\nTunai: Rp82.000\n\nTotal: Rp82.000")
    );
}

#[sqlx::test(migrations = "./migrations")]
async fn bulan_summary_with_top_categories(pool: PgPool) {
    let app = TestApp::new(pool.clone()).await;
    start(&app, TG).await;
    app.set_now(Utc.with_ymd_and_hms(2026, 12, 15, 5, 0, 0).unwrap());
    app.send_update(tg_text(1, TG, "kopi 18rb")).await;
    app.send_update(tg_text(2, TG, "bensin 50rb")).await;
    app.send_update(tg_text(3, TG, "+1jt gaji")).await;
    app.bot.take();
    app.send_update(tg_text(4, TG, "/bulan")).await;
    let sent = app.bot.take();
    assert_eq!(
        sent[0].text,
        "📊 Ringkasan bulan ini\n01 Des–31 Des\n\nPemasukan: Rp1.000.000\nPengeluaran: Rp68.000\nSelisih: +Rp932.000\n\nPengeluaran terbesar\n1. 🚗 Transportasi: Rp50.000\n2. 🍜 Makanan & Minuman: Rp18.000"
    );

    app.send_update(tg_text(5, TG, "/hari")).await;
    let sent = app.bot.take();
    assert!(sent[0].text.starts_with("📊 Ringkasan hari ini\n15 Des\n"));

    app.send_update(tg_text(6, TG, "/minggu")).await;
    let sent = app.bot.take();
    assert!(sent[0]
        .text
        .starts_with("📊 Ringkasan minggu ini\n14 Des–20 Des\n"));

    // Empty period: no "Pengeluaran terbesar" section.
    app.set_now(Utc.with_ymd_and_hms(2027, 3, 15, 5, 0, 0).unwrap());
    app.send_update(tg_text(7, TG, "/bulan")).await;
    let sent = app.bot.take();
    assert_eq!(
        sent[0].text,
        "📊 Ringkasan bulan ini\n01 Mar–31 Mar\n\nBelum ada transaksi di periode ini."
    );
}

#[sqlx::test(migrations = "./migrations")]
async fn undo_deletes_latest_own_tx(pool: PgPool) {
    let app = TestApp::new(pool.clone()).await;
    start(&app, TG).await;
    start(&app, TG2).await;
    let (u1, u2) = (user_id(&pool, TG).await, user_id(&pool, TG2).await);
    let g = groups::create_shared(&pool, u1, "Rumah").await.unwrap();
    sqlx::query("INSERT INTO group_members (group_id, user_id, role) VALUES ($1, $2, 'member')")
        .bind(g.id)
        .bind(u2)
        .execute(&pool)
        .await
        .unwrap();
    users::set_active_group(&pool, u1, g.id).await.unwrap();
    users::set_active_group(&pool, u2, g.id).await.unwrap();

    app.send_update(tg_text(1, TG, "kopi 18rb")).await;
    app.send_update(tg_text(2, TG2, "bensin 50rb")).await;
    app.bot.take();
    assert_eq!(tx_count(&pool).await, 2);

    app.send_update(tg_text(3, TG, "/undo")).await;
    let sent = app.bot.take();
    assert!(sent[0]
        .text
        .starts_with("↩️ Transaksi terakhir dibatalkan\n"));
    assert!(sent[0].text.contains("Rp18.000"));
    assert_eq!(tx_count(&pool).await, 1);
    let remaining: i64 = sqlx::query_scalar("SELECT amount FROM transactions")
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(remaining, 50_000);

    app.send_update(tg_text(4, TG, "/undo")).await;
    let sent = app.bot.take();
    assert_eq!(sent[0].text, "Belum ada transaksi yang bisa dibatalkan.");
    assert_eq!(tx_count(&pool).await, 1);
}

#[sqlx::test(migrations = "./migrations")]
async fn hapus_by_id_and_unknown_id(pool: PgPool) {
    let app = TestApp::new(pool.clone()).await;
    start(&app, TG).await;
    app.send_update(tg_text(1, TG, "kopi 18rb")).await;
    let id = short_id(&pool).await;
    app.bot.take();

    app.send_update(tg_text(2, TG, "/hapus zzzzz")).await;
    let sent = app.bot.take();
    assert_eq!(
        sent[0].text,
        "Transaksi dengan kode ZZZZZ tidak ditemukan. Cek kodenya di pesan konfirmasi transaksi."
    );
    assert_eq!(tx_count(&pool).await, 1);

    app.send_update(tg_text(3, TG, &format!("/hapus #{}", id.to_uppercase())))
        .await;
    let sent = app.bot.take();
    assert!(sent[0].text.starts_with("🗑 Transaksi dihapus\n"));
    assert_eq!(tx_count(&pool).await, 0);
}

#[sqlx::test(migrations = "./migrations")]
async fn edit_amount_vs_note(pool: PgPool) {
    let app = TestApp::new(pool.clone()).await;
    start(&app, TG).await;
    app.send_update(tg_text(1, TG, "kopi 18rb")).await;
    let id = short_id(&pool).await;
    app.bot.take();

    app.send_update(tg_text(2, TG, &format!("/edit {id} 30rb")))
        .await;
    let sent = app.bot.take();
    assert!(sent[0].text.starts_with("✏️ Transaksi diperbarui\n"));
    assert!(sent[0].text.contains("Rp30.000"));
    let (amount, note): (i64, String) = sqlx::query_as("SELECT amount, note FROM transactions")
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(amount, 30_000);
    assert_eq!(note, "Kopi");

    app.send_update(tg_text(3, TG, &format!("/edit {id} kopi susu")))
        .await;
    let sent = app.bot.take();
    assert!(sent[0]
        .text
        .starts_with("✏️ Transaksi diperbarui\n🍜 kopi susu"));
    let (amount, note): (i64, String) = sqlx::query_as("SELECT amount, note FROM transactions")
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(amount, 30_000);
    assert_eq!(note, "kopi susu");

    app.send_update(tg_text(4, TG, "/edit nope1 10rb")).await;
    let sent = app.bot.take();
    assert_eq!(
        sent[0].text,
        "Transaksi dengan kode NOPE1 tidak ditemukan. Cek kodenya di pesan konfirmasi transaksi."
    );
}

#[sqlx::test(migrations = "./migrations")]
async fn grup_switch_changes_where_next_tx_goes(pool: PgPool) {
    let app = TestApp::new(pool.clone()).await;
    start(&app, TG).await;
    let u1 = user_id(&pool, TG).await;
    let shared = groups::create_shared(&pool, u1, "Rumah").await.unwrap();

    app.send_update(tg_text(1, TG, "/grup")).await;
    let sent = app.bot.take();
    assert_eq!(sent.len(), 1);
    assert!(sent[0].text.ends_with("\nPilih grup tujuan:"));
    let kb = sent[0].kb.clone().expect("keyboard");
    assert_eq!(kb.len(), 2);
    assert!(kb.iter().all(|row| row.len() == 1));
    let texts: Vec<String> = kb
        .iter()
        .flatten()
        .map(|b| match b {
            InlineButton::Callback { text, .. } => text.clone(),
            InlineButton::Url { text, .. } => text.clone(),
        })
        .collect();
    assert!(texts[0].starts_with("✅ "));
    assert_eq!(texts[1], "Rumah");

    app.send_update(tg_callback(
        2,
        TG,
        &Callback::SetGroup(shared.id).encode(),
        77,
    ))
    .await;
    let sent = app.bot.take();
    assert!(sent
        .iter()
        .any(|s| s.kind == SentKind::Edit && s.text == "✅ Sekarang mencatat di grup Rumah"));
    assert!(sent
        .iter()
        .any(|s| s.kind == SentKind::Answer && s.text == "Grup diganti"));

    app.send_update(tg_text(3, TG, "kopi 18rb")).await;
    let gid: i64 = sqlx::query_scalar("SELECT group_id FROM transactions")
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(gid, shared.id);

    // A group the user is not in is rejected.
    app.bot.take();
    app.send_update(tg_callback(
        4,
        TG,
        &Callback::SetGroup(999_999).encode(),
        77,
    ))
    .await;
    let sent = app.bot.take();
    assert!(sent
        .iter()
        .any(|s| s.kind == SentKind::Answer && s.text == "Grup tidak ditemukan"));
}

#[sqlx::test(migrations = "./migrations")]
async fn hapus_and_edit_ignore_other_group_tx(pool: PgPool) {
    let app = TestApp::new(pool.clone()).await;
    start(&app, TG).await;
    let u1 = user_id(&pool, TG).await;
    let b = groups::create_shared(&pool, u1, "Rumah").await.unwrap();
    let personal = users::get(&pool, &cash_tracker::crypto::Crypto::for_tests(), u1)
        .await
        .unwrap()
        .active_group_id;

    users::set_active_group(&pool, u1, b.id).await.unwrap();
    app.send_update(tg_text(1, TG, "kopi 18rb")).await;
    let id = short_id(&pool).await;
    users::set_active_group(&pool, u1, personal).await.unwrap();
    app.bot.take();

    app.send_update(tg_text(2, TG, &format!("/hapus {id}")))
        .await;
    let sent = app.bot.take();
    assert_eq!(
        sent[0].text,
        format!(
            "Transaksi dengan kode {} tidak ditemukan. Cek kodenya di pesan konfirmasi transaksi.",
            id.to_uppercase()
        )
    );
    app.send_update(tg_text(3, TG, &format!("/edit {id} 30rb")))
        .await;
    let sent = app.bot.take();
    assert_eq!(
        sent[0].text,
        format!(
            "Transaksi dengan kode {} tidak ditemukan. Cek kodenya di pesan konfirmasi transaksi.",
            id.to_uppercase()
        )
    );

    let (amount, gid): (i64, i64) = sqlx::query_as("SELECT amount, group_id FROM transactions")
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!((amount, gid), (18_000, b.id));
}

#[sqlx::test(migrations = "./migrations")]
async fn grup_callback_for_non_member_group_rejected(pool: PgPool) {
    let app = TestApp::new(pool.clone()).await;
    start(&app, TG).await;
    start(&app, TG2).await;
    let (u1, u2) = (user_id(&pool, TG).await, user_id(&pool, TG2).await);
    let other = groups::create_shared(&pool, u2, "Orang Lain")
        .await
        .unwrap();
    let before = users::get(&pool, &cash_tracker::crypto::Crypto::for_tests(), u1)
        .await
        .unwrap()
        .active_group_id;

    app.send_update(tg_callback(
        2,
        TG,
        &Callback::SetGroup(other.id).encode(),
        77,
    ))
    .await;
    let sent = app.bot.take();
    assert!(sent
        .iter()
        .any(|s| s.kind == SentKind::Answer && s.text == "Grup tidak ditemukan"));
    assert!(!sent.iter().any(|s| s.kind == SentKind::Edit));
    assert_eq!(
        users::get(&pool, &cash_tracker::crypto::Crypto::for_tests(), u1)
            .await
            .unwrap()
            .active_group_id,
        before
    );
}

#[sqlx::test(migrations = "./migrations")]
async fn gajian_show_set_and_invalid(pool: PgPool) {
    let app = TestApp::new(pool.clone()).await;
    start(&app, TG).await;
    app.set_now(Utc.with_ymd_and_hms(2026, 12, 24, 5, 0, 0).unwrap());

    app.send_update(tg_text(1, TG, "/gajian")).await;
    let sent = app.bot.take();
    assert_eq!(
        sent[0].text,
        "📅 Siklus bulananmu mulai tanggal 1\nPeriode berjalan: 01 Des – 31 Des 2026\n\nUbah dengan: /gajian 25 atau /gajian akhir"
    );

    app.send_update(tg_text(2, TG, "/gajian 25")).await;
    let sent = app.bot.take();
    assert_eq!(
        sent[0].text,
        "✅ Siklus bulanan sekarang mulai tanggal 25.\nPeriode berjalan: 25 Nov – 24 Des 2026"
    );

    app.send_update(tg_text(3, TG, "/gajian")).await;
    assert!(app.bot.take()[0]
        .text
        .starts_with("📅 Siklus bulananmu mulai tanggal 25\n"));

    app.send_update(tg_text(4, TG, "/gajian akhir bulan")).await;
    let sent = app.bot.take();
    assert_eq!(
        sent[0].text,
        "✅ Siklus bulanan sekarang mulai akhir bulan.\nPeriode berjalan: 30 Nov – 30 Des 2026"
    );
    let uid = user_id(&pool, TG).await;
    let day: i16 = sqlx::query_scalar("SELECT period_start_day FROM users WHERE id = $1")
        .bind(uid)
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(day, 31);

    app.send_update(tg_text(5, TG, "/gajian")).await;
    assert!(app.bot.take()[0]
        .text
        .starts_with("📅 Siklus bulananmu mulai akhir bulan\n"));

    for (i, bad) in ["32", "0", "abc", "-3"].into_iter().enumerate() {
        app.send_update(tg_text(10 + i as i64, TG, &format!("/gajian {bad}")))
            .await;
        assert_eq!(
            app.bot.take()[0].text,
            "Tanggal harus 1–31, atau tulis: /gajian akhir"
        );
    }
}

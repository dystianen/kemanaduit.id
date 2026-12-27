mod common;

use cash_tracker::telegram::{
    callbacks::Callback,
    client::{InlineButton, Sent, SentKind},
};
use chrono::{NaiveDate, TimeZone, Utc};
use common::{tg_callback, tg_text, tg_text_at, TestApp};
use sqlx::PgPool;

const TG: i64 = 4242;

async fn start(app: &TestApp) {
    app.send_update(tg_text(1, TG, "/start")).await;
    app.bot.take();
}

async fn cat_id(pool: &PgPool, name: &str) -> i64 {
    sqlx::query_scalar("SELECT id FROM categories WHERE name = $1")
        .bind(name)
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

fn callback_data(sent: &[Sent]) -> Vec<String> {
    sent.iter()
        .filter_map(|s| s.kb.as_ref())
        .flatten()
        .flatten()
        .filter_map(|b| match b {
            InlineButton::Callback { data, .. } => Some(data.clone()),
            InlineButton::Url { .. } => None,
        })
        .collect()
}

async fn prompt_id(pool: &PgPool, kind: &str) -> i64 {
    sqlx::query_scalar("SELECT id FROM pending_prompts WHERE kind = $1")
        .bind(kind)
        .fetch_one(pool)
        .await
        .unwrap()
}

#[sqlx::test(migrations = "./migrations")]
async fn unknown_category_prompts_and_saves_on_pick(pool: PgPool) {
    let app = TestApp::new(pool.clone()).await;
    start(&app).await;
    app.send_update(tg_text(2, TG, "bayar arisan 200rb")).await;
    let sent = app.bot.take();
    assert_eq!(sent.len(), 1);
    assert_eq!(
        sent[0].text,
        "Transaksi ini masuk kategori apa?\n\n🧾 Bayar arisan · Rp200.000\n\nPilih salah satu di bawah 👇"
    );
    let kb = sent[0].kb.clone().expect("keyboard");
    assert!(kb.iter().flatten().count() > 5);
    assert_eq!(tx_count(&pool).await, 0);

    let pid = prompt_id(&pool, "category").await;
    let sosial = cat_id(&pool, "Sosial & Donasi").await;
    app.send_update(tg_callback(
        3,
        TG,
        &Callback::PromptCategory(pid, sosial).encode(),
        77,
    ))
    .await;
    assert_eq!(tx_count(&pool).await, 1);
    let cat: i64 = sqlx::query_scalar("SELECT category_id FROM transactions")
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(cat, sosial);
    let sent = app.bot.take();
    let edit = sent.iter().find(|s| s.kind == SentKind::Edit).unwrap();
    assert!(
        edit.text
            .contains("Mau aku ingat? Lain kali \"arisan\" otomatis masuk Sosial & Donasi."),
        "{}",
        edit.text
    );
    assert!(edit.text.starts_with("✅ "));
    assert!(prompt_id(&pool, "keyword").await > 0);
    let n: i64 = sqlx::query_scalar("SELECT count(*) FROM pending_prompts WHERE kind='category'")
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(n, 0);
}

#[sqlx::test(migrations = "./migrations")]
async fn double_tap_creates_one_transaction(pool: PgPool) {
    let app = TestApp::new(pool.clone()).await;
    start(&app).await;
    app.send_update(tg_text(2, TG, "bayar arisan 200rb")).await;
    let pid = prompt_id(&pool, "category").await;
    let sosial = cat_id(&pool, "Sosial & Donasi").await;
    let data = Callback::PromptCategory(pid, sosial).encode();
    app.send_update(tg_callback(3, TG, &data, 77)).await;
    app.bot.take();
    app.send_update(tg_callback(4, TG, &data, 77)).await;
    assert_eq!(tx_count(&pool).await, 1);
    let sent = app.bot.take();
    assert!(sent.iter().any(|s| s.text.contains("kedaluwarsa")));
}

#[sqlx::test(migrations = "./migrations")]
async fn learn_keyword_yes_then_auto(pool: PgPool) {
    let app = TestApp::new(pool.clone()).await;
    start(&app).await;
    app.send_update(tg_text(2, TG, "bayar arisan 200rb")).await;
    let pid = prompt_id(&pool, "category").await;
    let sosial = cat_id(&pool, "Sosial & Donasi").await;
    app.send_update(tg_callback(
        3,
        TG,
        &Callback::PromptCategory(pid, sosial).encode(),
        77,
    ))
    .await;
    app.bot.take();
    let kid = prompt_id(&pool, "keyword").await;
    app.send_update(tg_callback(
        4,
        TG,
        &Callback::LearnKeyword(kid, true).encode(),
        77,
    ))
    .await;
    let sent = app.bot.take();
    let edit = sent.iter().find(|s| s.kind == SentKind::Edit).unwrap();
    assert!(edit.text.starts_with("✅ "));
    assert!(edit
        .text
        .contains("🧠 Siap! Mulai sekarang \"arisan\" otomatis masuk Sosial & Donasi."));

    app.send_update(tg_text(5, TG, "bayar arisan 100rb")).await;
    let sent = app.bot.take();
    assert_eq!(sent.len(), 1);
    assert!(sent[0].text.starts_with("✅ "));
    assert_eq!(tx_count(&pool).await, 2);
    let n: i64 = sqlx::query_scalar("SELECT count(*) FROM pending_prompts")
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(n, 0);
    let cats: Vec<i64> = sqlx::query_scalar("SELECT category_id FROM transactions")
        .fetch_all(&pool)
        .await
        .unwrap();
    assert!(cats.iter().all(|c| *c == sosial));
}

#[sqlx::test(migrations = "./migrations")]
async fn learn_keyword_no_does_not_learn(pool: PgPool) {
    let app = TestApp::new(pool.clone()).await;
    start(&app).await;
    app.send_update(tg_text(2, TG, "bayar arisan 200rb")).await;
    let pid = prompt_id(&pool, "category").await;
    let sosial = cat_id(&pool, "Sosial & Donasi").await;
    app.send_update(tg_callback(
        3,
        TG,
        &Callback::PromptCategory(pid, sosial).encode(),
        77,
    ))
    .await;
    let kid = prompt_id(&pool, "keyword").await;
    app.bot.take();
    app.send_update(tg_callback(
        4,
        TG,
        &Callback::LearnKeyword(kid, false).encode(),
        77,
    ))
    .await;
    let sent = app.bot.take();
    let edit = sent.iter().find(|s| s.kind == SentKind::Edit).unwrap();
    assert!(!edit.text.contains("🧠"));
    app.send_update(tg_text(5, TG, "bayar arisan 100rb")).await;
    let sent = app.bot.take();
    assert!(sent[0]
        .text
        .starts_with("Transaksi ini masuk kategori apa?"));
}

#[sqlx::test(migrations = "./migrations")]
async fn mixed_known_and_unknown(pool: PgPool) {
    let app = TestApp::new(pool.clone()).await;
    start(&app).await;
    app.send_update(tg_text(2, TG, "kopi 18rb, arisan 200rb"))
        .await;
    let sent = app.bot.take();
    assert_eq!(sent.len(), 2);
    assert!(sent[0].text.starts_with("✅ "));
    assert!(sent[1]
        .text
        .starts_with("Transaksi ini masuk kategori apa?"));
    assert_eq!(tx_count(&pool).await, 1);
    let n: i64 = sqlx::query_scalar("SELECT count(*) FROM pending_prompts")
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(n, 1);
}

#[sqlx::test(migrations = "./migrations")]
async fn expired_prompt(pool: PgPool) {
    let app = TestApp::new(pool.clone()).await;
    start(&app).await;
    app.send_update(tg_text(2, TG, "bayar arisan 200rb")).await;
    app.bot.take();
    let pid = prompt_id(&pool, "category").await;
    sqlx::query("UPDATE pending_prompts SET expires_at = now() - interval '1 hour'")
        .execute(&pool)
        .await
        .unwrap();
    let sosial = cat_id(&pool, "Sosial & Donasi").await;
    app.send_update(tg_callback(
        3,
        TG,
        &Callback::PromptCategory(pid, sosial).encode(),
        77,
    ))
    .await;
    assert_eq!(tx_count(&pool).await, 0);
    let sent = app.bot.take();
    assert!(sent
        .iter()
        .any(|s| s.kind == SentKind::Answer && s.text.contains("kedaluwarsa")));
    let n: i64 = sqlx::query_scalar("SELECT count(*) FROM pending_prompts")
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(n, 0);
}

#[sqlx::test(migrations = "./migrations")]
async fn other_users_prompt_is_expired_answer(pool: PgPool) {
    let app = TestApp::new(pool.clone()).await;
    start(&app).await;
    app.send_update(tg_text(2, TG, "bayar arisan 200rb")).await;
    app.send_update(tg_text(3, TG + 1, "/start")).await;
    app.bot.take();
    let pid = prompt_id(&pool, "category").await;
    let sosial = cat_id(&pool, "Sosial & Donasi").await;
    app.send_update(tg_callback(
        4,
        TG + 1,
        &Callback::PromptCategory(pid, sosial).encode(),
        77,
    ))
    .await;
    assert_eq!(tx_count(&pool).await, 0);
    let sent = app.bot.take();
    assert!(sent.iter().any(|s| s.text.contains("kedaluwarsa")));
}

#[sqlx::test(migrations = "./migrations")]
async fn picking_an_income_category_records_income(pool: PgPool) {
    let app = TestApp::new(pool.clone()).await;
    start(&app).await;
    app.send_update(tg_text(2, TG, "freelance 400k")).await;
    let sent = app.bot.take();
    let pid = prompt_id(&pool, "category").await;
    let gaji = cat_id(&pool, "Gaji").await;
    let lain = cat_id(&pool, "Lainnya").await;
    // Both kinds are offered, the guessed (expense) kind first.
    let data = callback_data(&sent);
    let pos = |id| {
        data.iter()
            .position(|d| *d == Callback::PromptCategory(pid, id).encode())
            .expect("button")
    };
    assert!(pos(lain) < pos(gaji));

    app.send_update(tg_callback(
        3,
        TG,
        &Callback::PromptCategory(pid, gaji).encode(),
        77,
    ))
    .await;
    let (kind, cat): (String, i64) = sqlx::query_as("SELECT kind, category_id FROM transactions")
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!((kind.as_str(), cat), ("income", gaji));
    let sent = app.bot.take();
    assert!(sent
        .iter()
        .any(|s| s.text.starts_with("✅ Pemasukan tercatat")));
}

#[test]
fn encoded_callbacks_fit_in_64_bytes() {
    let m = i64::MAX;
    let all = [
        Callback::TxDelete(m),
        Callback::TxPickCategory(m),
        Callback::TxSetCategory(m, m),
        Callback::PromptCategory(m, m),
        Callback::LearnKeyword(m, true),
        Callback::LearnKeyword(m, false),
        Callback::SetGroup(m),
    ];
    for c in all {
        assert!(c.encode().len() <= 64, "{c:?}");
    }
}

#[sqlx::test(migrations = "./migrations")]
async fn callback_data_within_64_bytes(pool: PgPool) {
    let app = TestApp::new(pool.clone()).await;
    let mut all = Vec::new();
    app.send_update(tg_text(1, TG, "/start")).await;
    app.send_update(tg_text(2, TG, "bayar arisan 200rb, kopi 18rb"))
        .await;
    all.extend(app.bot.take());
    let pid = prompt_id(&pool, "category").await;
    let sosial = cat_id(&pool, "Sosial & Donasi").await;
    app.send_update(tg_callback(
        3,
        TG,
        &Callback::PromptCategory(pid, sosial).encode(),
        77,
    ))
    .await;
    all.extend(app.bot.take());
    let tx_id: i64 = sqlx::query_scalar("SELECT id FROM transactions ORDER BY id LIMIT 1")
        .fetch_one(&pool)
        .await
        .unwrap();
    app.send_update(tg_callback(
        4,
        TG,
        &Callback::TxPickCategory(tx_id).encode(),
        78,
    ))
    .await;
    all.extend(app.bot.take());
    let data = callback_data(&all);
    assert!(data.len() > 20, "expected many buttons, got {}", data.len());
    for d in data {
        assert!(d.len() <= 64, "{d}");
    }
}

#[sqlx::test(migrations = "./migrations")]
async fn malformed_payload_answers_expired(pool: PgPool) {
    let app = TestApp::new(pool.clone()).await;
    start(&app).await;
    app.send_update(tg_text(2, TG, "bayar arisan 200rb")).await;
    let pid = prompt_id(&pool, "category").await;
    sqlx::query("UPDATE pending_prompts SET payload = '{\"bogus\":1}'::jsonb")
        .execute(&pool)
        .await
        .unwrap();
    app.bot.take();
    let sosial = cat_id(&pool, "Sosial & Donasi").await;
    let st = app
        .send_update(tg_callback(
            3,
            TG,
            &Callback::PromptCategory(pid, sosial).encode(),
            77,
        ))
        .await;
    assert_eq!(st, axum::http::StatusCode::OK);
    assert_eq!(tx_count(&pool).await, 0);
    assert!(app
        .bot
        .take()
        .iter()
        .any(|s| s.kind == SentKind::Answer && s.text.contains("kedaluwarsa")));

    // Same for a keyword prompt.
    let user_id: i64 = sqlx::query_scalar("SELECT id FROM users")
        .fetch_one(&pool)
        .await
        .unwrap();
    let gid: i64 = sqlx::query_scalar("SELECT active_group_id FROM users")
        .fetch_one(&pool)
        .await
        .unwrap();
    let kid: i64 = sqlx::query_scalar(
        "INSERT INTO pending_prompts (user_id, group_id, kind, payload, expires_at) \
         VALUES ($1, $2, 'keyword', '[]'::jsonb, now() + interval '1 hour') RETURNING id",
    )
    .bind(user_id)
    .bind(gid)
    .fetch_one(&pool)
    .await
    .unwrap();
    app.send_update(tg_callback(
        4,
        TG,
        &Callback::LearnKeyword(kid, true).encode(),
        77,
    ))
    .await;
    assert!(app
        .bot
        .take()
        .iter()
        .any(|s| s.kind == SentKind::Answer && s.text.contains("kedaluwarsa")));
}

#[sqlx::test(migrations = "./migrations")]
async fn removed_member_gets_expired(pool: PgPool) {
    let app = TestApp::new(pool.clone()).await;
    start(&app).await;
    app.send_update(tg_text(2, TG, "bayar arisan 200rb")).await;
    app.bot.take();
    let pid = prompt_id(&pool, "category").await;
    sqlx::query("DELETE FROM group_members")
        .execute(&pool)
        .await
        .unwrap();
    let sosial = cat_id(&pool, "Sosial & Donasi").await;
    app.send_update(tg_callback(
        3,
        TG,
        &Callback::PromptCategory(pid, sosial).encode(),
        77,
    ))
    .await;
    assert_eq!(tx_count(&pool).await, 0);
    assert!(app
        .bot
        .take()
        .iter()
        .any(|s| s.text.contains("kedaluwarsa")));
}

#[sqlx::test(migrations = "./migrations")]
async fn keyword_prompt_of_other_user_not_consumed(pool: PgPool) {
    let app = TestApp::new(pool.clone()).await;
    start(&app).await;
    app.send_update(tg_text(2, TG, "bayar arisan 200rb")).await;
    let pid = prompt_id(&pool, "category").await;
    let sosial = cat_id(&pool, "Sosial & Donasi").await;
    app.send_update(tg_callback(
        3,
        TG,
        &Callback::PromptCategory(pid, sosial).encode(),
        77,
    ))
    .await;
    let kid = prompt_id(&pool, "keyword").await;
    app.send_update(tg_text(4, TG + 1, "/start")).await;
    app.bot.take();
    app.send_update(tg_callback(
        5,
        TG + 1,
        &Callback::LearnKeyword(kid, true).encode(),
        78,
    ))
    .await;
    assert!(app
        .bot
        .take()
        .iter()
        .any(|s| s.text.contains("kedaluwarsa")));
    assert_eq!(prompt_id(&pool, "keyword").await, kid);
}

#[sqlx::test(migrations = "./migrations")]
async fn kw_answer_keeps_tx_actions_and_missing_tx_clears_keyboard(pool: PgPool) {
    let app = TestApp::new(pool.clone()).await;
    start(&app).await;
    app.send_update(tg_text(2, TG, "bayar arisan 200rb")).await;
    let pid = prompt_id(&pool, "category").await;
    let sosial = cat_id(&pool, "Sosial & Donasi").await;
    app.send_update(tg_callback(
        3,
        TG,
        &Callback::PromptCategory(pid, sosial).encode(),
        77,
    ))
    .await;
    let kid = prompt_id(&pool, "keyword").await;
    app.bot.take();
    app.send_update(tg_callback(
        4,
        TG,
        &Callback::LearnKeyword(kid, true).encode(),
        77,
    ))
    .await;
    let sent = app.bot.take();
    let edit = sent.iter().find(|s| s.kind == SentKind::Edit).unwrap();
    assert_eq!(edit.kb.as_ref().unwrap()[0].len(), 2);

    // Missing tx: keyboard removed.
    sqlx::query("UPDATE categories SET keywords = '{}' WHERE id = $1")
        .bind(sosial)
        .execute(&pool)
        .await
        .unwrap();
    app.send_update(tg_text(5, TG, "bayar arisan 100rb")).await;
    let pid = prompt_id(&pool, "category").await;
    app.send_update(tg_callback(
        6,
        TG,
        &Callback::PromptCategory(pid, sosial).encode(),
        79,
    ))
    .await;
    let kid = prompt_id(&pool, "keyword").await;
    sqlx::query("DELETE FROM transactions")
        .execute(&pool)
        .await
        .unwrap();
    app.bot.take();
    app.send_update(tg_callback(
        7,
        TG,
        &Callback::LearnKeyword(kid, true).encode(),
        79,
    ))
    .await;
    let sent = app.bot.take();
    let edit = sent.iter().find(|s| s.kind == SentKind::Edit).unwrap();
    assert!(edit.kb.is_none());
}

async fn occurred_on(pool: &PgPool) -> NaiveDate {
    sqlx::query_scalar("SELECT occurred_on FROM transactions")
        .fetch_one(pool)
        .await
        .unwrap()
}

#[sqlx::test(migrations = "./migrations")]
async fn prompted_tx_uses_message_date_not_tap_date(pool: PgPool) {
    let app = TestApp::new(pool.clone()).await;
    start(&app).await;
    // 23:50 WIB on 24 Dec.
    let sent_at = Utc.with_ymd_and_hms(2026, 12, 24, 16, 50, 0).unwrap();
    app.set_now(sent_at);
    app.send_update(tg_text_at(2, TG, "bayar arisan 200rb", sent_at))
        .await;
    // Tapped the next morning (08:00 WIB, 25 Dec).
    app.set_now(Utc.with_ymd_and_hms(2026, 12, 25, 1, 0, 0).unwrap());
    let pid = prompt_id(&pool, "category").await;
    let sosial = cat_id(&pool, "Sosial & Donasi").await;
    app.send_update(tg_callback(
        3,
        TG,
        &Callback::PromptCategory(pid, sosial).encode(),
        77,
    ))
    .await;
    assert_eq!(
        occurred_on(&pool).await,
        NaiveDate::from_ymd_opt(2026, 12, 24).unwrap()
    );
}

#[sqlx::test(migrations = "./migrations")]
async fn legacy_prompt_payload_without_date_uses_today(pool: PgPool) {
    let app = TestApp::new(pool.clone()).await;
    start(&app).await;
    app.send_update(tg_text(2, TG, "bayar arisan 200rb")).await;
    let pid = prompt_id(&pool, "category").await;
    // Old payload shape: a bare ParsedTx.
    sqlx::query(
        "UPDATE pending_prompts SET payload = jsonb_build_object(            'kind', 'expense', 'amount', 200000, 'note', 'Bayar arisan',            'category_id', NULL, 'wallet_id', NULL, 'raw', 'bayar arisan 200rb')",
    )
    .execute(&pool)
    .await
    .unwrap();
    app.set_now(Utc.with_ymd_and_hms(2026, 12, 25, 1, 0, 0).unwrap());
    let sosial = cat_id(&pool, "Sosial & Donasi").await;
    app.send_update(tg_callback(
        3,
        TG,
        &Callback::PromptCategory(pid, sosial).encode(),
        77,
    ))
    .await;
    assert_eq!(tx_count(&pool).await, 1);
    assert_eq!(
        occurred_on(&pool).await,
        NaiveDate::from_ymd_opt(2026, 12, 25).unwrap()
    );
}

#[sqlx::test(migrations = "./migrations")]
async fn deleted_wallet_answer_passes_validation_message(pool: PgPool) {
    let app = TestApp::new(pool.clone()).await;
    start(&app).await;
    let gid: i64 = sqlx::query_scalar("SELECT active_group_id FROM users")
        .fetch_one(&pool)
        .await
        .unwrap();
    let wid: i64 = sqlx::query_scalar(
        "INSERT INTO wallets (group_id, name, kind, aliases)          VALUES ($1, 'Gopay', 'ewallet', '{gopay}') RETURNING id",
    )
    .bind(gid)
    .fetch_one(&pool)
    .await
    .unwrap();
    app.send_update(tg_text(2, TG, "bayar arisan 200rb pake gopay"))
        .await;
    let pid = prompt_id(&pool, "category").await;
    sqlx::query("DELETE FROM wallets WHERE id = $1")
        .bind(wid)
        .execute(&pool)
        .await
        .unwrap();
    app.bot.take();
    let sosial = cat_id(&pool, "Sosial & Donasi").await;
    app.send_update(tg_callback(
        3,
        TG,
        &Callback::PromptCategory(pid, sosial).encode(),
        77,
    ))
    .await;
    assert_eq!(tx_count(&pool).await, 0);
    let sent = app.bot.take();
    assert!(
        sent.iter()
            .any(|s| s.kind == SentKind::Answer && s.text == "Kantong tidak valid."),
        "{sent:?}"
    );
}

#[sqlx::test(migrations = "./migrations")]
async fn prompt_in_shared_group_names_the_group(pool: PgPool) {
    let app = TestApp::new(pool.clone()).await;
    start(&app).await;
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
    app.send_update(tg_text(2, TG, "bayar arisan 200rb")).await;
    let sent = app.bot.take();
    assert!(sent[0]
        .text
        .starts_with("Transaksi ini masuk kategori apa?"));
    assert!(
        sent[0]
            .text
            .starts_with("Transaksi ini masuk kategori apa?\n📁 Dicatat di grup Rumah\n\n"),
        "{}",
        sent[0].text
    );
}

mod common;

use std::io::Cursor;

use axum::{
    body::Body,
    http::{header, Method, Request, StatusCode},
};
use calamine::{open_workbook_from_rs, Data, Reader, Xlsx};
use cash_tracker::{
    domain::users,
    i18n::Lang,
    telegram::client::{InlineButton, SentKind},
};
use common::{tg_callback, tg_text, TestApp};
use http_body_util::BodyExt;
use serde_json::{json, Value};
use sqlx::PgPool;
use tower::ServiceExt;

const TG: i64 = 7_001;

async fn get_with_lang(app: &TestApp, path: &str, accept_language: &str) -> (StatusCode, Value) {
    let req = Request::builder()
        .method(Method::GET)
        .uri(path)
        .header(header::ACCEPT_LANGUAGE, accept_language)
        .body(Body::empty())
        .unwrap();
    let resp = app.router.clone().oneshot(req).await.unwrap();
    let status = resp.status();
    let bytes = resp.into_body().collect().await.unwrap().to_bytes();
    (status, serde_json::from_slice(&bytes).unwrap())
}

async fn set_lang(app: &TestApp, cookie: &str, lang: &str) {
    let (status, body) = app
        .request(
            Method::PATCH,
            "/api/me",
            Some(json!({ "language": lang })),
            Some(cookie),
        )
        .await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!(body["language"], lang);
}

/// Text message from a Telegram user with a client `language_code`.
fn tg_text_lang(update_id: i64, tg: i64, text: &str, code: &str) -> Value {
    json!({
        "update_id": update_id,
        "message": {
            "message_id": update_id,
            "from": {"id": tg, "first_name": "Sam", "language_code": code},
            "chat": {"id": tg, "type": "private"},
            "text": text,
            "date": 0
        }
    })
}

async fn tg_user(app: &TestApp, tg: i64) -> users::User {
    users::find_by_telegram_id(&app.pool, &cash_tracker::crypto::Crypto::for_tests(), tg)
        .await
        .unwrap()
        .expect("user exists")
}

fn button_data(kb: &[Vec<InlineButton>]) -> Vec<(String, String)> {
    kb.iter()
        .flatten()
        .map(|b| match b {
            InlineButton::Callback { text, data } => (text.clone(), data.clone()),
            InlineButton::Url { text, url } => (text.clone(), url.clone()),
        })
        .collect()
}

#[sqlx::test(migrations = "./migrations")]
async fn me_language_patch_and_invalid_422(pool: PgPool) {
    let app = TestApp::new(pool).await;
    let (_, cookie) = app.login(TG, "Rina").await;
    let (status, me) = app
        .request(Method::GET, "/api/me", None, Some(&cookie))
        .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(me["language"], "id");

    set_lang(&app, &cookie, "en").await;
    let (_, me) = app
        .request(Method::GET, "/api/me", None, Some(&cookie))
        .await;
    assert_eq!(me["language"], "en");

    // Other fields are left alone when only the language changes.
    let (status, body) = app
        .request(
            Method::PATCH,
            "/api/me",
            Some(json!({ "language": "fr" })),
            Some(&cookie),
        )
        .await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(body["error"], "validation");
    assert_eq!(body["message"], "Unknown language. Use \"id\" or \"en\".");

    let (status, _) = app
        .request(
            Method::PATCH,
            "/api/me",
            Some(json!({ "language": "EN" })),
            Some(&cookie),
        )
        .await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);

    // PATCH without `language` keeps it.
    let (_, me) = app
        .request(
            Method::PATCH,
            "/api/me",
            Some(json!({ "period_start_day": 25 })),
            Some(&cookie),
        )
        .await;
    assert_eq!(me["language"], "en");
    assert_eq!(me["period_start_day"], 25);
}

#[sqlx::test(migrations = "./migrations")]
async fn validation_errors_follow_user_language(pool: PgPool) {
    let app = TestApp::new(pool).await;
    let (user, cookie) = app.login(TG, "Rina").await;
    let path = format!("/api/groups/{}/transactions", user.active_group_id);
    let body = json!({"kind": "expense", "amount": 0});

    let (status, r) = app
        .request(Method::POST, &path, Some(body.clone()), Some(&cookie))
        .await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(
        r,
        json!({"error": "validation", "message": "Jumlah harus lebih dari 0."})
    );

    set_lang(&app, &cookie, "en").await;
    let (status, r) = app
        .request(Method::POST, &path, Some(body), Some(&cookie))
        .await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(
        r,
        json!({"error": "validation", "message": "Amount must be greater than 0."})
    );

    // Generic messages too: bad JSON, 404, 415.
    let (status, _, r) = app
        .request_raw(
            Method::POST,
            &path,
            "{not json",
            Some("application/json"),
            Some(&cookie),
        )
        .await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(r["message"], "Invalid request body.");
    let (status, r) = app
        .request(
            Method::GET,
            "/api/groups/999999/transactions",
            None,
            Some(&cookie),
        )
        .await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    assert_eq!(r["message"], "Not found.");
    let (status, _, r) = app
        .request_raw(Method::POST, &path, "", None, Some(&cookie))
        .await;
    assert_eq!(status, StatusCode::UNSUPPORTED_MEDIA_TYPE);
    assert_eq!(r["message"], "Content-Type must be application/json.");
}

#[sqlx::test(migrations = "./migrations")]
async fn unauthenticated_errors_use_accept_language(pool: PgPool) {
    let app = TestApp::new(pool).await;
    let (status, r) = get_with_lang(&app, "/api/me", "en-US,en;q=0.9").await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);
    assert_eq!(
        r,
        json!({"error": "unauthorized", "message": "Please sign in first."})
    );
    let (_, r) = get_with_lang(&app, "/api/me", "id-ID,id;q=0.9,en;q=0.8").await;
    assert_eq!(r["message"], "Silakan masuk terlebih dahulu.");
    let (_, r) = app.request(Method::GET, "/api/me", None, None).await;
    assert_eq!(r["message"], "Silakan masuk terlebih dahulu.");
}

#[sqlx::test(migrations = "./migrations")]
async fn dev_login_language_only_on_create(pool: PgPool) {
    let app = TestApp::new(pool).await;
    let (status, body) = app
        .request(
            Method::POST,
            "/api/auth/dev-login",
            Some(json!({"telegram_id": 77, "name": "Sam", "language": "en-GB"})),
            None,
        )
        .await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!(body["language"], "en");
    let (_, body) = app
        .request(
            Method::POST,
            "/api/auth/dev-login",
            Some(json!({"telegram_id": 77, "name": "Sam", "language": "id"})),
            None,
        )
        .await;
    assert_eq!(body["language"], "en", "existing users keep their language");
    let (_, body) = app
        .request(
            Method::POST,
            "/api/auth/dev-login",
            Some(json!({"telegram_id": 78, "name": "Budi"})),
            None,
        )
        .await;
    assert_eq!(body["language"], "id");
}

#[sqlx::test(migrations = "./migrations")]
async fn english_user_gets_english_seed(pool: PgPool) {
    let app = TestApp::new(pool).await;
    app.send_update(tg_text_lang(1, TG, "/start", "en")).await;
    app.bot.take();
    let user = tg_user(&app, TG).await;
    let names: Vec<String> =
        sqlx::query_scalar("SELECT name FROM categories WHERE group_id = $1 ORDER BY id")
            .bind(user.active_group_id)
            .fetch_all(&app.pool)
            .await
            .unwrap();
    assert_eq!(names[0], "Food & Drinks");
    assert!(names.contains(&"Other Income".to_string()));
    let wallet: String = sqlx::query_scalar("SELECT name FROM wallets WHERE group_id = $1")
        .bind(user.active_group_id)
        .fetch_one(&app.pool)
        .await
        .unwrap();
    assert_eq!(wallet, "Cash");

    // English keywords categorise right away; Indonesian ones still work.
    app.send_update(tg_text(2, TG, "coffee 25k")).await;
    app.send_update(tg_text(3, TG, "salary +5m")).await;
    app.send_update(tg_text(4, TG, "kopi 18rb")).await;
    let sent = app.bot.take();
    assert!(
        sent[0].text.starts_with(
            "✅ Expense recorded\n\n🍜 Coffee\nRp25.000\nFood & Drinks · from Cash\n\nSpent today: Rp25.000\nCode: "
        ),
        "{}",
        sent[0].text
    );
    assert!(sent[1]
        .text
        .starts_with("✅ Income recorded\n\n💼 Salary\nRp5.000.000\nSalary · into Cash"));
    assert!(sent[2].text.contains("Food & Drinks · from Cash"));
}

#[sqlx::test(migrations = "./migrations")]
async fn telegram_start_with_english_client(pool: PgPool) {
    let app = TestApp::new(pool).await;
    // No account yet: the reply follows the Telegram client language.
    app.send_update(tg_text_lang(1, TG, "kopi 18rb", "en"))
        .await;
    let sent = app.bot.take();
    assert_eq!(
        sent[0].text,
        "Hi! Type /start first to create your account."
    );
    app.send_update(tg_text_lang(2, TG, "halo", "id")).await;
    assert_eq!(
        app.bot.take()[0].text,
        "Halo! Ketik /start dulu supaya akunmu dibuat."
    );

    app.send_update(tg_text_lang(3, TG, "/start", "en-US"))
        .await;
    let sent = app.bot.take();
    assert!(
        sent[0]
            .text
            .starts_with("Hi, Sam! 👋\nWelcome to Kemanaduit."),
        "{}",
        sent[0].text
    );
    assert!(sent[0].text.contains("Dashboard sign-in link"));
    assert_eq!(tg_user(&app, TG).await.language, Lang::En);

    // A later /start from an Indonesian client keeps the stored language.
    app.send_update(tg_text_lang(4, TG, "/start", "id")).await;
    assert!(app.bot.take()[0].text.starts_with("Welcome back, Sam! 👋"));
    assert_eq!(tg_user(&app, TG).await.language, Lang::En);

    // Default for an unknown or missing language_code is Indonesian.
    app.send_update(tg_text_lang(5, TG + 1, "/start", "ru"))
        .await;
    assert!(app.bot.take()[0].text.starts_with("Halo, Sam! 👋"));
    assert_eq!(tg_user(&app, TG + 1).await.language, Lang::Id);
}

#[sqlx::test(migrations = "./migrations")]
async fn language_command_and_callback(pool: PgPool) {
    let app = TestApp::new(pool).await;
    app.send_update(tg_text(1, TG, "/start")).await;
    app.bot.take();

    app.send_update(tg_text(2, TG, "/bahasa")).await;
    let sent = app.bot.take();
    assert_eq!(
        sent[0].text,
        "🌐 Bahasa saat ini: Bahasa Indonesia\nPilih bahasa:"
    );
    assert_eq!(
        button_data(sent[0].kb.as_ref().unwrap()),
        [
            ("🇮🇩 Bahasa Indonesia".to_string(), "lg:id".to_string()),
            ("🇬🇧 English".to_string(), "lg:en".to_string())
        ]
    );

    app.send_update(tg_callback(3, TG, "lg:en", sent[0].message_id))
        .await;
    let sent = app.bot.take();
    let edit = sent.iter().find(|s| s.kind == SentKind::Edit).unwrap();
    assert_eq!(edit.text, "✅ Language set to English.");
    let answer = sent.iter().find(|s| s.kind == SentKind::Answer).unwrap();
    assert_eq!(answer.text, "✅ Language set to English.");
    assert_eq!(tg_user(&app, TG).await.language, Lang::En);

    app.send_update(tg_text(4, TG, "/language")).await;
    assert_eq!(
        app.bot.take()[0].text,
        "🌐 Current language: English\nChoose a language:"
    );
    app.send_update(tg_text(5, TG, "/help")).await;
    let help = app.bot.take()[0].text.clone();
    assert!(help.contains("/balance") && help.contains("/language") && !help.contains("/saldo"));

    app.send_update(tg_text(6, TG, "/language id")).await;
    assert_eq!(
        app.bot.take()[0].text,
        "✅ Bahasa diganti ke Bahasa Indonesia."
    );
    assert_eq!(tg_user(&app, TG).await.language, Lang::Id);
    app.send_update(tg_text(7, TG, "/bahasa en")).await;
    assert_eq!(app.bot.take()[0].text, "✅ Language set to English.");
    assert_eq!(tg_user(&app, TG).await.language, Lang::En);
}

#[sqlx::test(migrations = "./migrations")]
async fn english_aliases_and_replies(pool: PgPool) {
    let app = TestApp::new(pool).await;
    app.send_update(tg_text(1, TG, "/start")).await;
    app.send_update(tg_text(2, TG, "kopi 18rb")).await;
    app.bot.take();

    // Aliases work for an Indonesian user too.
    app.send_update(tg_text(3, TG, "/balance")).await;
    assert!(app.bot.take()[0].text.starts_with("👛 Saldo kantong ("));

    app.send_update(tg_text(4, TG, "/language en")).await;
    app.bot.take();
    app.send_update(tg_text(5, TG, "/balance")).await;
    assert!(app.bot.take()[0].text.starts_with("👛 Wallet balances ("));
    app.send_update(tg_text(6, TG, "/saldo")).await;
    assert!(app.bot.take()[0].text.starts_with("👛 Wallet balances ("));
    app.send_update(tg_text(7, TG, "/today")).await;
    let t = app.bot.take()[0].text.clone();
    assert!(t.starts_with("📊 Today's summary\n"), "{t}");
    assert!(
        t.contains("Income: Rp0\nExpenses: Rp18.000\nNet: -Rp18.000"),
        "{t}"
    );
    assert!(
        t.contains("Top expenses\n1. 🍜 Makanan & Minuman: Rp18.000"),
        "{t}"
    );
    app.send_update(tg_text(8, TG, "/week")).await;
    assert!(app.bot.take()[0].text.starts_with("📊 This week's summary"));
    app.send_update(tg_text(9, TG, "/month")).await;
    assert!(app.bot.take()[0]
        .text
        .starts_with("📊 This month's summary"));
    app.send_update(tg_text(10, TG, "/payday 25")).await;
    let t = app.bot.take()[0].text.clone();
    assert!(
        t.starts_with("✅ Your monthly cycle now starts on the 25th."),
        "{t}"
    );
    app.send_update(tg_text(11, TG, "/payday end")).await;
    assert!(app.bot.take()[0].text.contains("the end of the month"));
    app.send_update(tg_text(12, TG, "/group")).await;
    assert!(app.bot.take()[0]
        .text
        .starts_with("You're recording in group: "));

    // Localized domain validation in the bot.
    let code: String = sqlx::query_scalar("SELECT short_id FROM transactions LIMIT 1")
        .fetch_one(&app.pool)
        .await
        .unwrap();
    let long = "x".repeat(201);
    app.send_update(tg_text(13, TG, &format!("/edit {code} {long}")))
        .await;
    assert_eq!(
        app.bot.take()[0].text,
        "Note can be at most 200 characters."
    );
    app.send_update(tg_text(14, TG, "/delete zzzzz")).await;
    assert!(app.bot.take()[0]
        .text
        .starts_with("No transaction found with code ZZZZZ."));
    app.send_update(tg_text(15, TG, &format!("/delete {code}")))
        .await;
    assert_eq!(
        app.bot.take()[0].text,
        "🗑 Transaction deleted\n🍜 Kopi · Rp18.000 (Makanan & Minuman)"
    );
    app.send_update(tg_text(16, TG, "/undo")).await;
    assert_eq!(app.bot.take()[0].text, "There's nothing to undo yet.");
    app.send_update(tg_text(17, TG, "hello")).await;
    assert!(app.bot.take()[0]
        .text
        .starts_with("I couldn't find an amount"));
}

#[sqlx::test(migrations = "./migrations")]
async fn export_in_english(pool: PgPool) {
    let app = TestApp::new(pool).await;
    let (user, cookie) = app.login(TG, "Rina").await;
    set_lang(&app, &cookie, "en").await;
    let gid = user.active_group_id;
    let (status, _) = app
        .request(
            Method::POST,
            &format!("/api/groups/{gid}/transactions"),
            Some(json!({"kind": "expense", "amount": 18000, "note": "coffee"})),
            Some(&cookie),
        )
        .await;
    assert_eq!(status, StatusCode::CREATED);
    let (status, headers, bytes) = app
        .get_bytes(
            &format!("/api/groups/{gid}/transactions/export?kind=expense"),
            &cookie,
        )
        .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(
        headers[header::CONTENT_DISPOSITION],
        "attachment; filename=\"kemanaduit-transactions-all.xlsx\""
    );
    let mut wb: Xlsx<_> = open_workbook_from_rs(Cursor::new(bytes)).unwrap();
    assert_eq!(wb.sheet_names(), vec!["Transactions", "Summary"]);
    let r = wb.worksheet_range("Transactions").unwrap();
    assert_eq!(r.get((0, 0)), Some(&Data::String("Date".into())));
    assert_eq!(r.get((1, 1)), Some(&Data::String("Expense".into())));
    let r = wb.worksheet_range("Summary").unwrap();
    let filters = (0..r.height())
        .find(|&i| r.get((i, 0)) == Some(&Data::String("Active filters".into())))
        .unwrap();
    assert_eq!(
        r.get((filters, 1)),
        Some(&Data::String("Type: Expense".into()))
    );
}

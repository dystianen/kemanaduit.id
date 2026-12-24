mod common;

use axum::http::{Method, StatusCode};
use cash_tracker::telegram::{client::InlineButton, recurring};
use chrono::{DateTime, TimeZone, Utc};
use common::{tg_callback, tg_text, TestApp};
use serde_json::json;
use sqlx::PgPool;

const TG: i64 = 8181;

/// `h` is the Jakarta (UTC+7) local hour on 2026-12-`day`.
fn jakarta(day: u32, h: u32) -> DateTime<Utc> {
    Utc.with_ymd_and_hms(2026, 12, day, h, 0, 0).unwrap() - chrono::Duration::hours(7)
}

async fn count(pool: &PgPool, sql: &str) -> i64 {
    sqlx::query_scalar(sql).fetch_one(pool).await.unwrap()
}

#[sqlx::test(migrations = "./migrations")]
async fn api_crud_and_record_now(pool: PgPool) {
    let app = TestApp::new(pool.clone()).await;
    app.set_now(jakarta(10, 12));
    let (user, cookie) = app.login(TG, "Ani").await;
    let gid = user.active_group_id;
    let base = format!("/api/groups/{gid}/recurring");

    let (status, r) = app
        .request(
            Method::POST,
            &base,
            Some(
                json!({"kind": "expense", "amount": 54000, "note": "Netflix",
                        "frequency": "monthly", "next_on": "2026-12-31"}),
            ),
            Some(&cookie),
        )
        .await;
    assert_eq!(status, StatusCode::CREATED, "{r}");
    assert_eq!(r["day"], 31);
    assert_eq!(r["auto_record"], true);
    assert_eq!(r["remind_before"], 1);
    let id = r["id"].as_i64().unwrap();

    let (status, body) = app
        .request(
            Method::POST,
            &base,
            Some(json!({"kind": "expense", "amount": 0, "note": "x",
                        "frequency": "monthly", "next_on": "2026-12-31"})),
            Some(&cookie),
        )
        .await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY, "{body}");

    // Afford counts the bill still due this period.
    let (_, a) = app
        .request(
            Method::GET,
            &format!("/api/groups/{gid}/afford?amount=10000&item=kopi"),
            None,
            Some(&cookie),
        )
        .await;
    assert_eq!(a["bills_due"], 54000);

    // Paid early: recorded today, next is the end of January.
    let (status, rec) = app
        .request(
            Method::POST,
            &format!("{base}/{id}/record"),
            None,
            Some(&cookie),
        )
        .await;
    assert_eq!(status, StatusCode::CREATED, "{rec}");
    assert_eq!(rec["transaction"]["occurred_on"], "2026-12-10");
    assert_eq!(rec["recurring"]["next_on"], "2027-01-31");
    assert_eq!(rec["recurring"]["last_recorded_on"], "2026-12-10");

    let (status, list) = app.request(Method::GET, &base, None, Some(&cookie)).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(list.as_array().unwrap().len(), 1);

    let (_, other) = app.login(TG + 1, "Budi").await;
    let (status, _) = app.request(Method::GET, &base, None, Some(&other)).await;
    assert_eq!(status, StatusCode::NOT_FOUND);

    let (status, _) = app
        .request(Method::DELETE, &format!("{base}/{id}"), None, Some(&cookie))
        .await;
    assert_eq!(status, StatusCode::NO_CONTENT);
    // The recorded transaction stays.
    assert_eq!(count(&pool, "SELECT count(*) FROM transactions").await, 1);
}

#[sqlx::test(migrations = "./migrations")]
async fn scheduler_records_announces_and_warns(pool: PgPool) {
    let app = TestApp::new(pool.clone()).await;
    app.set_now(jakarta(14, 12));
    app.send_update(tg_text(1, TG, "/start")).await;
    app.bot.take();

    app.send_update(tg_text(2, TG, "/rutin netflix 54rb tgl 15"))
        .await;
    let sent = app.bot.take();
    assert!(sent[0].text.contains("Netflix"), "{}", sent[0].text);
    assert!(sent[0].text.contains("15 Des"), "{}", sent[0].text);
    // A manual one (no auto record) for the button flow.
    sqlx::query("UPDATE recurring SET auto_record = false WHERE note = 'Netflix'")
        .execute(&pool)
        .await
        .unwrap();
    app.send_update(tg_text(3, TG, "/rutin gaji 8jt tgl 15"))
        .await;
    app.bot.take();

    let st = &app.state;
    // Before 07:00 nothing happens.
    let s = recurring::tick(st, jakarta(14, 6)).await.unwrap();
    assert_eq!(s, recurring::TickStats::default());
    // The day before: heads-ups, once.
    let s = recurring::tick(st, jakarta(14, 8)).await.unwrap();
    assert_eq!(s.heads_up, 2);
    let sent = app.bot.take();
    assert!(sent.iter().any(|m| m.text.starts_with("⏰ Besok")));
    assert_eq!(
        recurring::tick(st, jakarta(14, 9)).await.unwrap().heads_up,
        0
    );

    // Due day: salary recorded, Netflix announced with a button.
    let s = recurring::tick(st, jakarta(15, 8)).await.unwrap();
    assert_eq!((s.recorded, s.announced), (1, 1));
    let sent = app.bot.take();
    let due = sent
        .iter()
        .find(|m| m.text.starts_with("🔔"))
        .expect("due msg");
    let data = match &due.kb.as_ref().unwrap()[0][0] {
        InlineButton::Callback { data, .. } => data.clone(),
        other => panic!("{other:?}"),
    };
    assert!(sent
        .iter()
        .any(|m| m.text.starts_with("🔁 Tercatat otomatis")));
    assert_eq!(
        count(
            &pool,
            "SELECT count(*) FROM transactions WHERE kind = 'income'"
        )
        .await,
        1
    );
    // Nothing more that day.
    assert_eq!(
        recurring::tick(st, jakarta(15, 9)).await.unwrap(),
        recurring::TickStats::default()
    );

    // Tapping "Catat" records Netflix on the 15th, once.
    app.send_update(tg_callback(4, TG, &data, due.message_id))
        .await;
    app.send_update(tg_callback(5, TG, &data, due.message_id))
        .await;
    let n = count(
        &pool,
        "SELECT count(*) FROM transactions WHERE note = 'Netflix' AND occurred_on = '2026-12-15'",
    )
    .await;
    assert_eq!(n, 1);

    // List and delete by name.
    app.bot.take();
    app.send_update(tg_text(6, TG, "/rutin")).await;
    let sent = app.bot.take();
    assert!(
        sent[0].text.contains("berikutnya 15 Jan"),
        "{}",
        sent[0].text
    );
    app.send_update(tg_text(7, TG, "/rutin hapus netflix"))
        .await;
    assert!(app.bot.take()[0].text.starts_with("🗑"));
    assert_eq!(count(&pool, "SELECT count(*) FROM recurring").await, 1);
}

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

#[sqlx::test(migrations = "./migrations")]
async fn installments_stay_due_until_paid_and_end_by_themselves(pool: PgPool) {
    let app = TestApp::new(pool.clone()).await;
    app.set_now(jakarta(4, 12));
    app.send_update(tg_text(1, TG, "/start")).await;
    app.bot.take();

    // 3 payments, the 2nd is next: one left after it.
    app.send_update(tg_text(2, TG, "/rutin kredivo 500rb tgl 5 3x ke-2"))
        .await;
    let sent = app.bot.take();
    assert!(sent[0].text.contains("cicilan 2/3"), "{}", sent[0].text);
    let (id, auto, total, paid): (i64, bool, Option<i32>, i32) =
        sqlx::query_as("SELECT id, auto_record, installments, installments_before FROM recurring")
            .fetch_one(&pool)
            .await
            .unwrap();
    assert_eq!((auto, total, paid), (false, Some(3), 1));

    // Due on the 5th: announced once, and still due days later.
    let st = &app.state;
    assert_eq!(
        recurring::tick(st, jakarta(5, 8)).await.unwrap().announced,
        1
    );
    assert_eq!(
        recurring::tick(st, jakarta(8, 8)).await.unwrap().announced,
        0
    );
    let next: chrono::NaiveDate = sqlx::query_scalar("SELECT next_on FROM recurring WHERE id = $1")
        .bind(id)
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(next.to_string(), "2026-12-05");

    // Paid late on the web: recorded on its due date, next month comes up.
    app.set_now(jakarta(8, 12));
    let (user, cookie) = app.login(TG, "Ani").await;
    let base = format!("/api/groups/{}/recurring", user.active_group_id);
    let (status, rec) = app
        .request(
            Method::POST,
            &format!("{base}/{id}/record"),
            None,
            Some(&cookie),
        )
        .await;
    assert_eq!(status, StatusCode::CREATED, "{rec}");
    assert_eq!(rec["transaction"]["occurred_on"], "2026-12-05");
    assert_eq!(rec["recurring"]["next_on"], "2027-01-05");
    assert_eq!(rec["recurring"]["installments_paid"], 2);
    assert_eq!(rec["recurring"]["active"], true);

    // Skipping records nothing.
    let (status, skipped) = app
        .request(
            Method::POST,
            &format!("{base}/{id}/skip"),
            None,
            Some(&cookie),
        )
        .await;
    assert_eq!(status, StatusCode::OK, "{skipped}");
    assert_eq!(skipped["next_on"], "2027-02-05");
    assert_eq!(skipped["installments_paid"], 2);

    // The last payment ends the plan.
    let (_, rec) = app
        .request(
            Method::POST,
            &format!("{base}/{id}/record"),
            None,
            Some(&cookie),
        )
        .await;
    assert_eq!(rec["recurring"]["installments_paid"], 3);
    assert_eq!(rec["recurring"]["active"], false);
    let (status, _) = app
        .request(
            Method::POST,
            &format!("{base}/{id}/record"),
            None,
            Some(&cookie),
        )
        .await;
    assert_eq!(status, StatusCode::NOT_FOUND);

    // Paid before >= total is rejected.
    let (status, _) = app
        .request(
            Method::POST,
            &base,
            Some(json!({"kind": "expense", "amount": 1000, "note": "x",
                        "frequency": "monthly", "next_on": "2026-12-31",
                        "installments": 2, "installments_before": 2})),
            Some(&cookie),
        )
        .await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
}

#[sqlx::test(migrations = "./migrations")]
async fn trend_by_period(pool: PgPool) {
    let app = TestApp::new(pool.clone()).await;
    app.set_now(jakarta(20, 12));
    let (user, cookie) = app.login(TG, "Ani").await;
    let gid = user.active_group_id;
    for (date, kind, amount) in [
        ("2026-12-02", "expense", 10000),
        ("2026-11-15", "income", 50000),
        ("2026-07-01", "expense", 999),
    ] {
        let (status, body) = app
            .request(
                Method::POST,
                &format!("/api/groups/{gid}/transactions"),
                Some(json!({"kind": kind, "amount": amount, "note": "x", "occurred_on": date})),
                Some(&cookie),
            )
            .await;
        assert_eq!(status, StatusCode::CREATED, "{body}");
    }
    let (status, t) = app
        .request(
            Method::GET,
            &format!("/api/groups/{gid}/reports/trend?to=2026-12-20&periods=3"),
            None,
            Some(&cookie),
        )
        .await;
    assert_eq!(status, StatusCode::OK, "{t}");
    let t = t.as_array().unwrap();
    assert_eq!(t.len(), 3);
    assert_eq!(t[0]["from"], "2026-10-01");
    assert_eq!(t[1]["income"], 50000);
    assert_eq!(t[2]["to"], "2026-12-31");
    assert_eq!(t[2]["expense"], 10000);
    let (status, _) = app
        .request(
            Method::GET,
            &format!("/api/groups/{gid}/reports/trend?to=2026-12-20&periods=99"),
            None,
            Some(&cookie),
        )
        .await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
}

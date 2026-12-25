mod common;

use axum::http::{Method, StatusCode};
use chrono::{DateTime, Duration, NaiveDate, TimeZone, Utc};
use common::{tg_callback, tg_text_at, TestApp};
use serde_json::{json, Value};
use sqlx::PgPool;

const TG: i64 = 6363;

/// Noon in Jakarta (UTC+7) on `ymd`.
fn noon(ymd: &str) -> DateTime<Utc> {
    let d: NaiveDate = ymd.parse().unwrap();
    Utc.from_utc_datetime(&d.and_hms_opt(5, 0, 0).unwrap())
}

async fn spend(app: &TestApp, gid: i64, cookie: &str, cat: i64, amount: i64, on: NaiveDate) {
    let (status, body) = app
        .request(
            Method::POST,
            &format!("/api/groups/{gid}/transactions"),
            Some(json!({"kind": "expense", "amount": amount, "note": "makan",
                        "category_id": cat, "occurred_on": on})),
            Some(cookie),
        )
        .await;
    assert_eq!(status, StatusCode::CREATED, "{body}");
}

async fn food_category(app: &TestApp, gid: i64, cookie: &str) -> i64 {
    let (_, cats) = app
        .request(
            Method::GET,
            &format!("/api/groups/{gid}/categories"),
            None,
            Some(cookie),
        )
        .await;
    cats.as_array()
        .unwrap()
        .iter()
        .find(|c| c["kind"] == "expense")
        .unwrap()["id"]
        .as_i64()
        .unwrap()
}

async fn challenge(app: &TestApp, gid: i64, cookie: &str) -> Value {
    let (status, s) = app
        .request(
            Method::GET,
            &format!("/api/groups/{gid}/challenge"),
            None,
            Some(cookie),
        )
        .await;
    assert_eq!(status, StatusCode::OK, "{s}");
    s
}

/// Four weeks of 3 × 150rb food before Monday 14 Dec.
async fn seed_history(app: &TestApp, gid: i64, cookie: &str) -> i64 {
    let cat = food_category(app, gid, cookie).await;
    let start: NaiveDate = "2026-11-16".parse().unwrap();
    for w in 0..4 {
        for d in [0, 2, 4] {
            spend(
                app,
                gid,
                cookie,
                cat,
                150_000,
                start + Duration::days(w * 7 + d),
            )
            .await;
        }
    }
    cat
}

#[sqlx::test(migrations = "./migrations")]
async fn offers_pick_and_settle_a_cap(pool: PgPool) {
    let app = TestApp::new(pool).await;
    app.set_now(noon("2026-12-14"));
    let (user, cookie) = app.login(TG, "Ani").await;
    let gid = user.active_group_id;
    let cat = seed_history(&app, gid, &cookie).await;

    let s = challenge(&app, gid, &cookie).await;
    assert_eq!(s["week_start"], "2026-12-14");
    assert_eq!(s["week_end"], "2026-12-20");
    assert!(s["current"].is_null());
    let offers = s["offers"].as_array().unwrap();
    assert_eq!(offers.len(), 3);
    assert_eq!(offers[0]["kind"], "category_cap");
    assert_eq!(offers[0]["category"]["id"], cat);
    assert_eq!(offers[0]["baseline"], 450_000);
    assert_eq!(offers[0]["target"], 360_000);
    assert_eq!(offers[1]["kind"], "total_cap");
    assert_eq!(offers[1]["target"], 400_000);
    assert_eq!(offers[2]["kind"], "no_spend");
    // 4 spending-free days a week → target 4 (capped).
    assert_eq!(offers[2]["target"], 4);

    let (status, c) = app
        .request(
            Method::POST,
            &format!("/api/groups/{gid}/challenge"),
            Some(json!({"option": 0})),
            Some(&cookie),
        )
        .await;
    assert_eq!(status, StatusCode::CREATED, "{c}");
    assert_eq!(c["status"], "active");
    let (status, _) = app
        .request(
            Method::POST,
            &format!("/api/groups/{gid}/challenge"),
            Some(json!({"option": 1})),
            Some(&cookie),
        )
        .await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);

    spend(
        &app,
        gid,
        &cookie,
        cat,
        100_000,
        "2026-12-15".parse().unwrap(),
    )
    .await;
    app.set_now(noon("2026-12-16"));
    let s = challenge(&app, gid, &cookie).await;
    assert_eq!(s["current"]["current"], 100_000);
    assert_eq!(s["current"]["status"], "active");
    assert_eq!(s["current"]["over"], false);
    assert!(s["offers"].as_array().unwrap().is_empty());

    // Next Monday: won, +100 XP, new offers.
    app.set_now(noon("2026-12-21"));
    let s = challenge(&app, gid, &cookie).await;
    assert_eq!(s["last"]["status"], "won");
    assert!(s["current"].is_null());
    assert_eq!(s["offers"].as_array().unwrap().len(), 3);
    let (_, xp_rows) = app
        .request(Method::GET, "/api/me/progress", None, Some(&cookie))
        .await;
    let before: i64 = xp_rows["xp"].as_i64().unwrap();
    // Reading again does not award twice.
    challenge(&app, gid, &cookie).await;
    let (_, p) = app
        .request(Method::GET, "/api/me/progress", None, Some(&cookie))
        .await;
    assert_eq!(p["xp"].as_i64().unwrap(), before);
    assert!(before >= 100);
}

#[sqlx::test(migrations = "./migrations")]
async fn over_cap_is_lost_and_no_spend_wins_early(pool: PgPool) {
    let app = TestApp::new(pool).await;
    app.set_now(noon("2026-12-14"));
    let (user, cookie) = app.login(TG, "Ani").await;
    let gid = user.active_group_id;
    let cat = seed_history(&app, gid, &cookie).await;

    app.request(
        Method::POST,
        &format!("/api/groups/{gid}/challenge"),
        Some(json!({"option": 1})),
        Some(&cookie),
    )
    .await;
    spend(
        &app,
        gid,
        &cookie,
        cat,
        500_000,
        "2026-12-14".parse().unwrap(),
    )
    .await;
    let s = challenge(&app, gid, &cookie).await;
    assert_eq!(s["current"]["over"], true);
    assert_eq!(s["current"]["status"], "active");
    app.set_now(noon("2026-12-21"));
    assert_eq!(
        challenge(&app, gid, &cookie).await["last"]["status"],
        "lost"
    );

    // No-spend: 4 days, won on Friday (Mon–Thu without spending).
    app.request(
        Method::POST,
        &format!("/api/groups/{gid}/challenge"),
        Some(json!({"option": 2})),
        Some(&cookie),
    )
    .await;
    app.set_now(noon("2026-12-24"));
    let s = challenge(&app, gid, &cookie).await;
    assert_eq!(s["current"]["current"], 3);
    assert_eq!(s["current"]["status"], "active");
    app.set_now(noon("2026-12-25"));
    let s = challenge(&app, gid, &cookie).await;
    assert_eq!(s["current"]["current"], 4);
    assert_eq!(s["current"]["status"], "won");
}

#[sqlx::test(migrations = "./migrations")]
async fn new_user_gets_simple_offers_and_bot_picks(pool: PgPool) {
    let app = TestApp::new(pool).await;
    app.set_now(noon("2026-12-14"));
    let (user, cookie) = app.login(TG, "Ani").await;
    let gid = user.active_group_id;
    let s = challenge(&app, gid, &cookie).await;
    let kinds: Vec<&str> = s["offers"]
        .as_array()
        .unwrap()
        .iter()
        .map(|o| o["kind"].as_str().unwrap())
        .collect();
    assert_eq!(kinds, ["no_spend", "record_days"]);

    app.bot.take();
    app.send_update(tg_text_at(1, TG, "/tantangan", noon("2026-12-14")))
        .await;
    let sent = app.bot.take();
    assert!(
        sent[0].text.contains("Pilih tantangan minggu ini"),
        "{}",
        sent[0].text
    );
    assert!(sent[0]
        .text
        .contains("2. 📝 Catat keuangan 6 dari 7 hari · +70 XP"));
    let kb = sent[0].kb.as_ref().unwrap();
    assert_eq!(kb[0].len(), 2);

    app.send_update(tg_callback(2, TG, "ch:1", sent[0].message_id))
        .await;
    let sent = app.bot.take();
    let edited = sent
        .iter()
        .find(|m| m.text.starts_with("🏁 Tantangan dipilih!"))
        .unwrap();
    assert!(edited.text.contains("Progres 0 dari 6"), "{}", edited.text);
    let s = challenge(&app, gid, &cookie).await;
    assert_eq!(s["current"]["kind"], "record_days");
}

#[sqlx::test(migrations = "./migrations")]
async fn family_members_each_have_their_own_and_see_each_other(pool: PgPool) {
    let app = TestApp::new(pool.clone()).await;
    app.set_now(noon("2026-12-14"));
    let (ani, ani_cookie) = app.login(TG, "Ani").await;
    let (budi, budi_cookie) = app.login(TG + 1, "Budi").await;
    let (_, g) = app
        .request(
            Method::POST,
            "/api/groups",
            Some(json!({"name": "Keluarga"})),
            Some(&ani_cookie),
        )
        .await;
    let fam = g["id"].as_i64().unwrap();
    sqlx::query("INSERT INTO group_members (group_id, user_id, role) VALUES ($1, $2, 'member')")
        .bind(fam)
        .bind(budi.id)
        .execute(&pool)
        .await
        .unwrap();

    // Budi usually spends 150rb × 3 a week in the family group; Ani nothing there.
    let cat = seed_history(&app, fam, &budi_cookie).await;

    let budi_offers = challenge(&app, fam, &budi_cookie).await;
    assert_eq!(budi_offers["offers"][0]["kind"], "category_cap");
    let ani_offers = challenge(&app, fam, &ani_cookie).await;
    assert_eq!(ani_offers["offers"][0]["kind"], "no_spend");
    // Personal and family are separate.
    let personal = challenge(&app, ani.active_group_id, &ani_cookie).await;
    assert!(personal["current"].is_null());

    for (cookie, option) in [(&budi_cookie, 0), (&ani_cookie, 0)] {
        let (status, body) = app
            .request(
                Method::POST,
                &format!("/api/groups/{fam}/challenge"),
                Some(json!({"option": option})),
                Some(cookie),
            )
            .await;
        assert_eq!(status, StatusCode::CREATED, "{body}");
    }
    // Ani can still pick one in Personal the same week.
    let (status, _) = app
        .request(
            Method::POST,
            &format!("/api/groups/{}/challenge", ani.active_group_id),
            Some(json!({"option": 0})),
            Some(&ani_cookie),
        )
        .await;
    assert_eq!(status, StatusCode::CREATED);

    // Ani's spending does not count towards Budi's cap; Budi's own does.
    spend(
        &app,
        fam,
        &ani_cookie,
        cat,
        300_000,
        "2026-12-14".parse().unwrap(),
    )
    .await;
    spend(
        &app,
        fam,
        &budi_cookie,
        cat,
        400_000,
        "2026-12-15".parse().unwrap(),
    )
    .await;
    app.set_now(noon("2026-12-15"));

    let (status, board) = app
        .request(
            Method::GET,
            &format!("/api/groups/{fam}/challenge/board"),
            None,
            Some(&ani_cookie),
        )
        .await;
    assert_eq!(status, StatusCode::OK, "{board}");
    let rows = board.as_array().unwrap();
    let budi_row = rows.iter().find(|r| r["display_name"] == "Budi").unwrap();
    assert_eq!(budi_row["challenge"]["current"], 400_000);
    assert_eq!(budi_row["challenge"]["over"], true);
    assert_eq!(budi_row["week_spent"], 400_000);
    assert_eq!(budi_row["usual_weekly"], 450_000);
    assert_eq!(budi_row["ahead_of_pace"], true);
    let ani_row = rows.iter().find(|r| r["display_name"] == "Ani").unwrap();
    assert_eq!(ani_row["challenge"]["kind"], "no_spend");
    // No history for Ani: no pace flag.
    assert_eq!(ani_row["ahead_of_pace"], false);

    // Outsiders can't see the board.
    let (_, other) = app.login(TG + 2, "Cici").await;
    let (status, _) = app
        .request(
            Method::GET,
            &format!("/api/groups/{fam}/challenge/board"),
            None,
            Some(&other),
        )
        .await;
    assert_eq!(status, StatusCode::NOT_FOUND);
}

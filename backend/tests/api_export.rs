mod common;

use std::io::Cursor;

use axum::http::{header, Method, StatusCode};
use calamine::{open_workbook_from_rs, Data, Range, Reader, Xlsx};
use common::TestApp;
use serde_json::{json, Value};
use sqlx::PgPool;

fn export_url(gid: i64, query: &str) -> String {
    format!("/api/groups/{gid}/transactions/export{query}")
}

async fn category_id(app: &TestApp, gid: i64, cookie: &str, kind: &str) -> (i64, String) {
    let (_, body) = app
        .request(
            Method::GET,
            &format!("/api/groups/{gid}/categories"),
            None,
            Some(cookie),
        )
        .await;
    let c = body
        .as_array()
        .unwrap()
        .iter()
        .find(|c| c["kind"] == kind)
        .unwrap();
    (
        c["id"].as_i64().unwrap(),
        c["name"].as_str().unwrap().into(),
    )
}

async fn add(app: &TestApp, gid: i64, cookie: &str, body: Value) {
    let (st, b) = app
        .request(
            Method::POST,
            &format!("/api/groups/{gid}/transactions"),
            Some(body),
            Some(cookie),
        )
        .await;
    assert_eq!(st, StatusCode::CREATED, "{b}");
}

/// Three transactions: two expenses (Dec 3, Dec 20) and one income (Nov 30).
async fn seed(app: &TestApp, gid: i64, cookie: &str) -> (i64, String) {
    let (exp, exp_name) = category_id(app, gid, cookie, "expense").await;
    add(app, gid, cookie, json!({"kind": "expense", "amount": 18000, "category_id": exp, "note": "kopi", "occurred_on": "2026-12-03"})).await;
    add(app, gid, cookie, json!({"kind": "expense", "amount": 25000, "note": "=HYPERLINK(\"http://x\")", "occurred_on": "2026-12-20"})).await;
    add(
        app,
        gid,
        cookie,
        json!({"kind": "income", "amount": 5000000, "note": "gaji", "occurred_on": "2026-11-30"}),
    )
    .await;
    (exp, exp_name)
}

fn sheet(bytes: Vec<u8>, name: &str) -> Range<Data> {
    let mut wb: Xlsx<_> = open_workbook_from_rs(Cursor::new(bytes)).expect("valid xlsx");
    wb.worksheet_range(name).expect("sheet")
}

fn text(r: &Range<Data>, row: usize, col: usize) -> String {
    match r.get((row, col)) {
        Some(Data::String(s)) => s.clone(),
        other => panic!("({row},{col}) not a string: {other:?}"),
    }
}

/// Data rows (excluding header and total row).
fn data_rows(r: &Range<Data>) -> usize {
    r.height() - 2
}

#[sqlx::test(migrations = "./migrations")]
async fn export_ok_with_headers(pool: PgPool) {
    let app = TestApp::new(pool).await;
    let (user, cookie) = app.login(1, "Anto").await;
    let gid = user.active_group_id;
    seed(&app, gid, &cookie).await;

    let (st, headers, bytes) = app.get_bytes(&export_url(gid, ""), &cookie).await;
    assert_eq!(st, StatusCode::OK);
    assert_eq!(
        headers[header::CONTENT_TYPE],
        "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet"
    );
    assert_eq!(
        headers[header::CONTENT_DISPOSITION],
        "attachment; filename=\"kemanaduit-transaksi-semua.xlsx\""
    );
    assert_eq!(headers[header::CACHE_CONTROL], "no-store");

    let r = sheet(bytes.clone(), "Transaksi");
    assert_eq!(data_rows(&r), 3);
    // Personal group: no "Dicatat oleh" column.
    assert_eq!(text(&r, 0, 5), "Pemasukan");
    // Newest first; the injection payload stays a literal string.
    assert_eq!(text(&r, 1, 3), "=HYPERLINK(\"http://x\")");
    assert_eq!(text(&r, 3, 1), "Pemasukan");
    let s = sheet(bytes, "Ringkasan");
    let row = (0..s.height())
        .find(|&i| s.get((i, 0)) == Some(&Data::String("Total Pengeluaran".into())))
        .unwrap();
    assert_eq!(s.get((row, 1)), Some(&Data::Float(43000.0)));
}

#[sqlx::test(migrations = "./migrations")]
async fn export_applies_filters_and_range(pool: PgPool) {
    let app = TestApp::new(pool).await;
    let (user, cookie) = app.login(1, "Anto").await;
    let gid = user.active_group_id;
    let (cat, cat_name) = seed(&app, gid, &cookie).await;

    let (st, _, bytes) = app
        .get_bytes(&export_url(gid, "?kind=expense"), &cookie)
        .await;
    assert_eq!(st, StatusCode::OK);
    let r = sheet(bytes, "Transaksi");
    assert_eq!(data_rows(&r), 2);
    for row in 1..=2 {
        assert_eq!(text(&r, row, 1), "Pengeluaran");
    }

    let (st, headers, bytes) = app
        .get_bytes(&export_url(gid, "?from=2026-12-01&to=2026-12-31"), &cookie)
        .await;
    assert_eq!(st, StatusCode::OK);
    assert_eq!(
        headers[header::CONTENT_DISPOSITION],
        "attachment; filename=\"kemanaduit-transaksi-2026-12-01_2026-12-31.xlsx\""
    );
    assert_eq!(data_rows(&sheet(bytes.clone(), "Transaksi")), 2);
    let s = sheet(bytes, "Ringkasan");
    assert_eq!(text(&s, 2, 1), "1 Desember 2026 – 31 Desember 2026");

    let (_, _, bytes) = app
        .get_bytes(
            &export_url(gid, &format!("?kind=expense&category_id={cat}&q=kopi")),
            &cookie,
        )
        .await;
    assert_eq!(data_rows(&sheet(bytes.clone(), "Transaksi")), 1);
    let s = sheet(bytes, "Ringkasan");
    assert_eq!(
        text(&s, 3, 1),
        format!("Jenis: Pengeluaran; Kategori: {cat_name}; Cari: kopi")
    );
}

#[sqlx::test(migrations = "./migrations")]
async fn export_shared_group_shows_recorder(pool: PgPool) {
    let app = TestApp::new(pool).await;
    let (_, cookie) = app.login(1, "Anto").await;
    let (st, g) = app
        .request(
            Method::POST,
            "/api/groups",
            Some(json!({"name": "Rumah"})),
            Some(&cookie),
        )
        .await;
    assert_eq!(st, StatusCode::CREATED);
    let gid = g["id"].as_i64().unwrap();
    seed(&app, gid, &cookie).await;
    let (st, headers, bytes) = app.get_bytes(&export_url(gid, ""), &cookie).await;
    assert_eq!(st, StatusCode::OK);
    // The group name never leaks into the filename.
    let disp = headers[header::CONTENT_DISPOSITION].to_str().unwrap();
    assert!(!disp.contains("Rumah"));
    let r = sheet(bytes, "Transaksi");
    assert_eq!(text(&r, 0, 5), "Dicatat oleh");
    assert_eq!(text(&r, 1, 5), "Anto");
}

#[sqlx::test(migrations = "./migrations")]
async fn export_non_member_404(pool: PgPool) {
    let app = TestApp::new(pool).await;
    let (owner, cookie) = app.login(1, "Anto").await;
    seed(&app, owner.active_group_id, &cookie).await;
    let (_, other) = app.login(2, "Budi").await;
    let (st, _, bytes) = app
        .get_bytes(&export_url(owner.active_group_id, ""), &other)
        .await;
    assert_eq!(st, StatusCode::NOT_FOUND);
    assert!(!String::from_utf8_lossy(&bytes).contains("kopi"));
}

#[sqlx::test(migrations = "./migrations")]
async fn export_invalid_params_422(pool: PgPool) {
    let app = TestApp::new(pool).await;
    let (user, cookie) = app.login(1, "Anto").await;
    let gid = user.active_group_id;
    for q in [
        "?kind=transfer",
        "?from=kemarin",
        "?category_id=abc",
        "?from=2026-12-31&to=2026-12-01",
    ] {
        let (st, _, _) = app.get_bytes(&export_url(gid, q), &cookie).await;
        assert_eq!(st, StatusCode::UNPROCESSABLE_ENTITY, "{q}");
    }
    let (st, _) = app
        .request(Method::GET, &export_url(gid, ""), None, None)
        .await;
    assert_eq!(st, StatusCode::UNAUTHORIZED);
}

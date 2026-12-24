mod common;

use axum::http::{Method, StatusCode};
use cash_tracker::domain::{categories, groups};
use common::TestApp;
use serde_json::{json, Value};
use sqlx::PgPool;

fn path(gid: i64) -> String {
    format!("/api/groups/{gid}/categories")
}

async fn create(app: &TestApp, gid: i64, cookie: &str, body: Value) -> (StatusCode, Value) {
    app.request(Method::POST, &path(gid), Some(body), Some(cookie))
        .await
}

async fn list(app: &TestApp, gid: i64, cookie: &str) -> Vec<Value> {
    let (status, body) = app
        .request(Method::GET, &path(gid), None, Some(cookie))
        .await;
    assert_eq!(status, StatusCode::OK);
    body.as_array().unwrap().clone()
}

fn find<'a>(list: &'a [Value], name: &str) -> &'a Value {
    list.iter().find(|c| c["name"] == name).unwrap()
}

#[sqlx::test(migrations = "./migrations")]
async fn list_seeded_14(pool: PgPool) {
    let app = TestApp::new(pool).await;
    let (user, cookie) = app.login(1, "Anto").await;
    let items = list(&app, user.active_group_id, &cookie).await;
    assert_eq!(items.len(), 14);
    let kinds: Vec<&str> = items.iter().map(|c| c["kind"].as_str().unwrap()).collect();
    let first_income = kinds.iter().position(|k| *k == "income").unwrap();
    assert!(first_income > 0);
    assert!(kinds[..first_income].iter().all(|k| *k == "expense"));
    assert!(kinds[first_income..].iter().all(|k| *k == "income"));
    let makan = find(&items, "Makanan & Minuman");
    assert!(makan["keywords"]
        .as_array()
        .unwrap()
        .contains(&json!("kopi")));
    assert!(makan.get("group_id").is_none());
}

#[sqlx::test(migrations = "./migrations")]
async fn create_with_keywords_normalized(pool: PgPool) {
    let app = TestApp::new(pool).await;
    let (user, cookie) = app.login(1, "Anto").await;
    let (status, body) = create(
        &app,
        user.active_group_id,
        &cookie,
        json!({"name": "  Olahraga ", "kind": "expense", "keywords": ["  Gym", "gym", "Lari", "  "]}),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED);
    assert_eq!(body["name"], "Olahraga");
    assert_eq!(body["keywords"], json!(["gym", "lari"]));
    assert_eq!(body["icon"], "📦");
    assert_eq!(body["color"], "#94a3b8");
}

#[sqlx::test(migrations = "./migrations")]
async fn duplicate_keyword_other_category_422(pool: PgPool) {
    let app = TestApp::new(pool).await;
    let (user, cookie) = app.login(1, "Anto").await;
    let gid = user.active_group_id;
    let (status, body) = create(
        &app,
        gid,
        &cookie,
        json!({"name": "Kafe", "kind": "expense", "keywords": ["latte", "Kopi"]}),
    )
    .await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(body["error"], "validation");
    assert_eq!(
        body["message"],
        "Keyword \"kopi\" sudah digunakan di kategori \"Makanan & Minuman\"."
    );
    assert_eq!(list(&app, gid, &cookie).await.len(), 14);
}

#[sqlx::test(migrations = "./migrations")]
async fn update_conflict_422_but_own_keywords_ok(pool: PgPool) {
    let app = TestApp::new(pool).await;
    let (user, cookie) = app.login(1, "Anto").await;
    let gid = user.active_group_id;
    let (_, cat) = create(
        &app,
        gid,
        &cookie,
        json!({"name": "Olahraga", "kind": "expense", "keywords": ["gym"]}),
    )
    .await;
    let item = format!("{}/{}", path(gid), cat["id"]);
    let (s, body) = app
        .request(
            Method::PATCH,
            &item,
            Some(json!({"name": "Olahraga", "kind": "expense", "keywords": ["gym", "nasi"]})),
            Some(&cookie),
        )
        .await;
    assert_eq!(s, StatusCode::UNPROCESSABLE_ENTITY);
    assert!(body["message"]
        .as_str()
        .unwrap()
        .contains("Makanan & Minuman"));
    // Keeping its own keyword is fine; icon/color None keep current values.
    let (s, body) = app
        .request(
            Method::PATCH,
            &item,
            Some(json!({"name": "Fitness", "kind": "expense", "keywords": ["gym", "lari"], "icon": "🏋️"})),
            Some(&cookie),
        )
        .await;
    assert_eq!(s, StatusCode::OK);
    assert_eq!(body["name"], "Fitness");
    assert_eq!(body["keywords"], json!(["gym", "lari"]));
    assert_eq!(body["icon"], "🏋️");
    assert_eq!(body["color"], "#94a3b8");
}

#[sqlx::test(migrations = "./migrations")]
async fn too_many_keywords_422(pool: PgPool) {
    let app = TestApp::new(pool).await;
    let (user, cookie) = app.login(1, "Anto").await;
    let kws: Vec<String> = (0..31).map(|i| format!("kw{i}")).collect();
    let (status, body) = create(
        &app,
        user.active_group_id,
        &cookie,
        json!({"name": "Banyak", "kind": "expense", "keywords": kws}),
    )
    .await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(body["message"], "Maksimal 30 keyword per kategori.");
}

#[sqlx::test(migrations = "./migrations")]
async fn name_validation_422(pool: PgPool) {
    let app = TestApp::new(pool).await;
    let (user, cookie) = app.login(1, "Anto").await;
    let gid = user.active_group_id;
    let (s, b) = create(&app, gid, &cookie, json!({"name": "  ", "kind": "expense"})).await;
    assert_eq!(s, StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(b["message"], "Nama kategori wajib diisi.");
    let (s, b) = create(
        &app,
        gid,
        &cookie,
        json!({"name": "transportasi", "kind": "expense"}),
    )
    .await;
    assert_eq!(s, StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(b["message"], "Nama kategori sudah dipakai.");
}

#[sqlx::test(migrations = "./migrations")]
async fn invalid_color_422(pool: PgPool) {
    let app = TestApp::new(pool).await;
    let (user, cookie) = app.login(1, "Anto").await;
    let gid = user.active_group_id;
    for color in ["red", "#12345", "#12345g", "#1234567"] {
        let (s, _) = create(
            &app,
            gid,
            &cookie,
            json!({"name": "Warna", "kind": "expense", "color": color}),
        )
        .await;
        assert_eq!(s, StatusCode::UNPROCESSABLE_ENTITY, "{color}");
    }
    let (s, b) = create(
        &app,
        gid,
        &cookie,
        json!({"name": "Warna", "kind": "expense", "color": "#AbCdEf"}),
    )
    .await;
    assert_eq!(s, StatusCode::CREATED);
    assert_eq!(b["color"], "#AbCdEf");
}

#[sqlx::test(migrations = "./migrations")]
async fn same_keyword_other_group_ok(pool: PgPool) {
    let app = TestApp::new(pool.clone()).await;
    let (user, cookie) = app.login(1, "Anto").await;
    let shared = groups::create_shared(&pool, user.id, "Rumah")
        .await
        .unwrap();
    let (status, _) = create(
        &app,
        user.active_group_id,
        &cookie,
        json!({"name": "Olahraga", "kind": "expense", "keywords": ["gym"]}),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED);
    let (status, body) = create(
        &app,
        shared.id,
        &cookie,
        json!({"name": "Olahraga", "kind": "expense", "keywords": ["gym"]}),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED);
    assert_eq!(body["keywords"], json!(["gym"]));
}

#[sqlx::test(migrations = "./migrations")]
async fn delete_nulls_transactions(pool: PgPool) {
    let app = TestApp::new(pool.clone()).await;
    let (user, cookie) = app.login(1, "Anto").await;
    let gid = user.active_group_id;
    let items = list(&app, gid, &cookie).await;
    let cat_id = find(&items, "Transportasi")["id"].as_i64().unwrap();
    sqlx::query(
        "INSERT INTO transactions (short_id, group_id, kind, amount, category_id, wallet_id, occurred_on, source, created_by) \
         VALUES ('abc12', $1, 'expense', 5000, $2, (SELECT id FROM wallets WHERE group_id = $1), CURRENT_DATE, 'web', $3)",
    )
    .bind(gid)
    .bind(cat_id)
    .bind(user.id)
    .execute(&pool)
    .await
    .unwrap();
    let (status, _) = app
        .request(
            Method::DELETE,
            &format!("{}/{cat_id}", path(gid)),
            None,
            Some(&cookie),
        )
        .await;
    assert_eq!(status, StatusCode::NO_CONTENT);
    let cid: Option<i64> =
        sqlx::query_scalar("SELECT category_id FROM transactions WHERE short_id = 'abc12'")
            .fetch_one(&pool)
            .await
            .unwrap();
    assert_eq!(cid, None);
    assert_eq!(list(&app, gid, &cookie).await.len(), 13);
}

#[sqlx::test(migrations = "./migrations")]
async fn category_other_group_404(pool: PgPool) {
    let app = TestApp::new(pool.clone()).await;
    let (user, cookie) = app.login(1, "Anto").await;
    let shared = groups::create_shared(&pool, user.id, "Rumah")
        .await
        .unwrap();
    let items = list(&app, user.active_group_id, &cookie).await;
    let id_personal = items[0]["id"].as_i64().unwrap();
    let item = format!("{}/{id_personal}", path(shared.id));
    let body = json!({"name": "Hack", "kind": "expense"});
    let (s, _) = app
        .request(Method::PATCH, &item, Some(body), Some(&cookie))
        .await;
    assert_eq!(s, StatusCode::NOT_FOUND);
    let (s, _) = app
        .request(Method::DELETE, &item, None, Some(&cookie))
        .await;
    assert_eq!(s, StatusCode::NOT_FOUND);
}

#[sqlx::test(migrations = "./migrations")]
async fn non_member_404(pool: PgPool) {
    let app = TestApp::new(pool).await;
    let (user, owner) = app.login(1, "Anto").await;
    let gid = user.active_group_id;
    let (_, other) = app.login(2, "Budi").await;
    let items = list(&app, gid, &owner).await;
    let id = items[0]["id"].as_i64().unwrap();
    let body = json!({"name": "X", "kind": "expense"});
    let item = format!("{}/{id}", path(gid));
    let (s, _) = app
        .request(Method::GET, &path(gid), None, Some(&other))
        .await;
    assert_eq!(s, StatusCode::NOT_FOUND);
    let (s, _) = app
        .request(Method::POST, &path(gid), Some(body.clone()), Some(&other))
        .await;
    assert_eq!(s, StatusCode::NOT_FOUND);
    let (s, _) = app
        .request(Method::PATCH, &item, Some(body), Some(&other))
        .await;
    assert_eq!(s, StatusCode::NOT_FOUND);
    let (s, _) = app.request(Method::DELETE, &item, None, Some(&other)).await;
    assert_eq!(s, StatusCode::NOT_FOUND);
}

#[sqlx::test(migrations = "./migrations")]
async fn non_json_post_415(pool: PgPool) {
    let app = TestApp::new(pool).await;
    let (user, cookie) = app.login(1, "Anto").await;
    let (status, _, _) = app
        .request_raw(
            Method::POST,
            &path(user.active_group_id),
            "name=X",
            Some("text/plain"),
            Some(&cookie),
        )
        .await;
    assert_eq!(status, StatusCode::UNSUPPORTED_MEDIA_TYPE);
}

#[sqlx::test(migrations = "./migrations")]
async fn add_keyword_adds_and_rejects_conflict(pool: PgPool) {
    let app = TestApp::new(pool.clone()).await;
    let (user, cookie) = app.login(1, "Anto").await;
    let gid = user.active_group_id;
    let items = list(&app, gid, &cookie).await;
    let transport = find(&items, "Transportasi")["id"].as_i64().unwrap();

    categories::add_keyword(&pool, gid, transport, "  Tol ")
        .await
        .unwrap();
    // Idempotent for the same category.
    categories::add_keyword(&pool, gid, transport, "tol")
        .await
        .unwrap();
    let cat = categories::get(&pool, gid, transport).await.unwrap();
    assert_eq!(cat.keywords.iter().filter(|k| *k == "tol").count(), 1);

    let err = categories::add_keyword(&pool, gid, transport, "Kopi")
        .await
        .unwrap_err();
    assert!(format!("{err:?}").contains("Makanan & Minuman"), "{err:?}");
    let cat = categories::get(&pool, gid, transport).await.unwrap();
    assert!(!cat.keywords.contains(&"kopi".to_string()));

    let refs = categories::refs(&pool, gid).await.unwrap();
    assert_eq!(refs.len(), 14);
    assert!(refs
        .iter()
        .any(|r| r.id == transport && r.keywords.contains(&"tol".to_string())));
}

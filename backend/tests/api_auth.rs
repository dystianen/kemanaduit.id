mod common;

use axum::http::{header, Method, StatusCode};
use cash_tracker::config::Config;
use cash_tracker::domain::sessions;
use common::TestApp;
use hmac::{Hmac, KeyInit, Mac};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use sqlx::PgPool;

fn now() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_secs() as i64
}

/// Signs a Login Widget payload; values are given as strings for hashing,
/// `numeric` keys are emitted as JSON numbers in the body.
fn widget_payload(fields: &[(&str, &str)], bot_token: &str) -> Value {
    let mut sorted: Vec<(String, String)> = fields
        .iter()
        .map(|(k, v)| (k.to_string(), v.to_string()))
        .collect();
    sorted.sort();
    let dcs = sorted
        .iter()
        .map(|(k, v)| format!("{k}={v}"))
        .collect::<Vec<_>>()
        .join("\n");
    let secret = Sha256::digest(bot_token.as_bytes());
    let mut mac = <Hmac<Sha256> as KeyInit>::new_from_slice(&secret).unwrap();
    mac.update(dcs.as_bytes());
    let hash = hex::encode(mac.finalize().into_bytes());
    let mut obj = serde_json::Map::new();
    for (k, v) in sorted {
        let val = if k == "id" || k == "auth_date" {
            json!(v.parse::<i64>().unwrap())
        } else {
            json!(v)
        };
        obj.insert(k, val);
    }
    obj.insert("hash".into(), json!(hash));
    Value::Object(obj)
}

fn valid_payload(auth_date: i64) -> Value {
    widget_payload(
        &[
            ("id", "4242"),
            ("first_name", "Dys"),
            ("username", "dys"),
            ("auth_date", &auth_date.to_string()),
        ],
        "test-token",
    )
}

#[sqlx::test(migrations = "./migrations")]
async fn telegram_login_creates_user_and_sets_cookie(pool: PgPool) {
    let app = TestApp::new(pool).await;
    let (status, headers, body) = app
        .request_full(
            Method::POST,
            "/api/auth/telegram",
            Some(valid_payload(now())),
            None,
        )
        .await;
    assert_eq!(status, StatusCode::OK, "{body}");
    let cookie = headers
        .get(header::SET_COOKIE)
        .expect("set-cookie")
        .to_str()
        .unwrap();
    assert!(cookie.starts_with("ct_session="), "{cookie}");
    assert!(cookie.contains("HttpOnly"));
    assert!(cookie.contains("SameSite=Strict"));
    assert!(cookie.contains("Path=/"));
    assert!(cookie.contains("Max-Age=2592000"));
    assert!(!cookie.contains("Secure"), "test config is insecure");
    assert_eq!(body["groups"].as_array().unwrap().len(), 1);
    assert_eq!(body["display_name"], "D***", "names are stored masked");
    assert_eq!(
        body["telegram_username"],
        Value::Null,
        "usernames are not stored"
    );
    assert_eq!(body["timezone"], "Asia/Jakarta");
    assert_eq!(body["timezone_auto"], true);
    assert_eq!(body["period_start_day"], 1);
    assert_eq!(body["active_group_id"], body["groups"][0]["id"]);

    // the cookie works
    let session = cookie.split(';').next().unwrap();
    let (status, me) = app
        .request(Method::GET, "/api/me", None, Some(session))
        .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(me["id"], body["id"]);
}

#[sqlx::test(migrations = "./migrations")]
async fn telegram_login_language_is_not_part_of_the_signature(pool: PgPool) {
    let app = TestApp::new(pool).await;
    let mut payload = valid_payload(now());
    payload["language"] = json!("en-US");
    let (status, body) = app
        .request(Method::POST, "/api/auth/telegram", Some(payload), None)
        .await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!(body["language"], "en");
    // Existing account: the language is not overwritten.
    let mut payload = valid_payload(now());
    payload["language"] = json!("id");
    let (_, body) = app
        .request(Method::POST, "/api/auth/telegram", Some(payload), None)
        .await;
    assert_eq!(body["language"], "en");
}

#[sqlx::test(migrations = "./migrations")]
async fn cookie_is_secure_when_configured(pool: PgPool) {
    let mut config = Config::for_tests("postgres://unused");
    config.cookie_secure = true;
    let app = TestApp::with_config(pool, config).await;
    let (status, headers, _) = app
        .request_full(
            Method::POST,
            "/api/auth/telegram",
            Some(valid_payload(now())),
            None,
        )
        .await;
    assert_eq!(status, StatusCode::OK);
    let cookie = headers.get(header::SET_COOKIE).unwrap().to_str().unwrap();
    assert!(cookie.contains("; Secure"), "{cookie}");
}

#[sqlx::test(migrations = "./migrations")]
async fn telegram_login_bad_hash_401(pool: PgPool) {
    let app = TestApp::new(pool).await;
    let mut payload = valid_payload(now());
    payload["first_name"] = json!("Eve");
    let (status, headers, body) = app
        .request_full(Method::POST, "/api/auth/telegram", Some(payload), None)
        .await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);
    assert_eq!(body["error"], "unauthorized");
    assert!(headers.get(header::SET_COOKIE).is_none());

    // signed with another bot token
    let forged = widget_payload(
        &[
            ("id", "4242"),
            ("first_name", "Dys"),
            ("auth_date", &now().to_string()),
        ],
        "other-token",
    );
    let (status, _) = app
        .request(Method::POST, "/api/auth/telegram", Some(forged), None)
        .await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);

    // no user may have been created
    let n: i64 = sqlx::query_scalar("SELECT count(*) FROM users")
        .fetch_one(&app.pool)
        .await
        .unwrap();
    assert_eq!(n, 0);
}

#[sqlx::test(migrations = "./migrations")]
async fn telegram_login_expired_or_future_401(pool: PgPool) {
    let app = TestApp::new(pool).await;
    for date in [now() - 2 * 86400, now() + 3600] {
        let (status, _) = app
            .request(
                Method::POST,
                "/api/auth/telegram",
                Some(valid_payload(date)),
                None,
            )
            .await;
        assert_eq!(status, StatusCode::UNAUTHORIZED, "auth_date {date}");
    }
}

#[sqlx::test(migrations = "./migrations")]
async fn telegram_login_rejects_malformed_payload_401(pool: PgPool) {
    let app = TestApp::new(pool).await;
    for payload in [
        json!({}),
        json!({"id": 1, "first_name": "A", "auth_date": now()}),
        json!({"id": 1, "hash": 5}),
        json!({"id": {"x": 1}, "hash": "ab"}),
    ] {
        let (status, _) = app
            .request(Method::POST, "/api/auth/telegram", Some(payload), None)
            .await;
        assert_eq!(status, StatusCode::UNAUTHORIZED);
    }
}

#[sqlx::test(migrations = "./migrations")]
async fn me_requires_session_401(pool: PgPool) {
    let app = TestApp::new(pool).await;
    let (status, body) = app.request(Method::GET, "/api/me", None, None).await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);
    assert_eq!(body["error"], "unauthorized");
    let (status, _) = app
        .request(Method::GET, "/api/me", None, Some("ct_session=bogus"))
        .await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);
}

#[sqlx::test(migrations = "./migrations")]
async fn expired_session_401(pool: PgPool) {
    let app = TestApp::new(pool.clone()).await;
    let (_, cookie) = app.login(1, "Ani").await;
    let (status, _) = app
        .request(Method::GET, "/api/me", None, Some(&cookie))
        .await;
    assert_eq!(status, StatusCode::OK);
    sqlx::query("UPDATE sessions SET expires_at = now() - interval '1 second'")
        .execute(&pool)
        .await
        .unwrap();
    let (status, _) = app
        .request(Method::GET, "/api/me", None, Some(&cookie))
        .await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);
}

#[sqlx::test(migrations = "./migrations")]
async fn session_stores_only_hash(pool: PgPool) {
    let app = TestApp::new(pool.clone()).await;
    let (_, cookie) = app.login(1, "Ani").await;
    let token = cookie.strip_prefix("ct_session=").unwrap();
    let stored: String = sqlx::query_scalar("SELECT token_hash FROM sessions")
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_ne!(stored, token);
    assert_eq!(stored, cash_tracker::util::sha256_hex(token));
}

#[sqlx::test(migrations = "./migrations")]
async fn logout_deletes_session_and_clears_cookie(pool: PgPool) {
    let app = TestApp::new(pool).await;
    let (_, cookie) = app.login(1, "Ani").await;
    let (status, headers, _) = app
        .request_full(Method::POST, "/api/auth/logout", None, Some(&cookie))
        .await;
    assert_eq!(status, StatusCode::NO_CONTENT);
    let set = headers.get(header::SET_COOKIE).unwrap().to_str().unwrap();
    assert!(set.starts_with("ct_session=;"), "{set}");
    assert!(set.contains("Max-Age=0"));
    let (status, _) = app
        .request(Method::GET, "/api/me", None, Some(&cookie))
        .await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);
}

#[sqlx::test(migrations = "./migrations")]
async fn magic_link_single_use(pool: PgPool) {
    let app = TestApp::new(pool.clone()).await;
    let (user, _) = app.login(1, "Ani").await;
    let token = sessions::create_magic_link(&pool, user.id).await.unwrap();

    let (status, headers, body) = app
        .request_full(
            Method::POST,
            "/api/auth/magic",
            Some(json!({"token": token})),
            None,
        )
        .await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!(body["id"], user.id);
    assert!(headers
        .get(header::SET_COOKIE)
        .unwrap()
        .to_str()
        .unwrap()
        .starts_with("ct_session="));

    let (status, _) = app
        .request(
            Method::POST,
            "/api/auth/magic",
            Some(json!({"token": token})),
            None,
        )
        .await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);
}

#[sqlx::test(migrations = "./migrations")]
async fn magic_link_expired_or_unknown_401(pool: PgPool) {
    let app = TestApp::new(pool.clone()).await;
    let (user, _) = app.login(1, "Ani").await;
    let token = sessions::create_magic_link(&pool, user.id).await.unwrap();
    sqlx::query("UPDATE magic_links SET expires_at = now() - interval '1 second'")
        .execute(&pool)
        .await
        .unwrap();
    for t in [token.as_str(), "nope"] {
        let (status, _) = app
            .request(
                Method::POST,
                "/api/auth/magic",
                Some(json!({"token": t})),
                None,
            )
            .await;
        assert_eq!(status, StatusCode::UNAUTHORIZED);
    }
}

#[sqlx::test(migrations = "./migrations")]
async fn magic_link_concurrent_use_only_one_wins(pool: PgPool) {
    let app = TestApp::new(pool.clone()).await;
    let (user, _) = app.login(1, "Ani").await;
    let token = sessions::create_magic_link(&pool, user.id).await.unwrap();
    let (a, b) = tokio::join!(
        sessions::consume_magic_link(&pool, &token),
        sessions::consume_magic_link(&pool, &token)
    );
    assert_eq!(a.is_ok() as u8 + b.is_ok() as u8, 1);
}

#[sqlx::test(migrations = "./migrations")]
async fn dev_login_works_when_enabled(pool: PgPool) {
    let app = TestApp::new(pool).await;
    let (status, headers, body) = app
        .request_full(
            Method::POST,
            "/api/auth/dev-login",
            Some(json!({"telegram_id": 77, "name": "Budi"})),
            None,
        )
        .await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!(body["display_name"], "Bu***");
    assert!(headers.get(header::SET_COOKIE).is_some());
}

#[sqlx::test(migrations = "./migrations")]
async fn dev_login_disabled_404(pool: PgPool) {
    let mut config = Config::for_tests("postgres://unused");
    config.dev_login = false;
    let app = TestApp::with_config(pool.clone(), config).await;
    let (status, headers, _) = app
        .request_full(
            Method::POST,
            "/api/auth/dev-login",
            Some(json!({"telegram_id": 77, "name": "Budi"})),
            None,
        )
        .await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    assert!(headers.get(header::SET_COOKIE).is_none());
    let n: i64 = sqlx::query_scalar("SELECT count(*) FROM users")
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(n, 0);
}

#[sqlx::test(migrations = "./migrations")]
async fn config_endpoint_is_public(pool: PgPool) {
    let app = TestApp::new(pool).await;
    let (status, body) = app.request(Method::GET, "/api/config", None, None).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(
        body,
        json!({
            "bot_username": "test_bot",
            "dev_login": true,
            "google_client_id": "test-client",
            "receipt_scan": true,
            "vapid_public_key": "test-vapid-public-key"
        })
    );
}

#[sqlx::test(migrations = "./migrations")]
async fn mutation_requires_json_415(pool: PgPool) {
    let app = TestApp::new(pool).await;
    let (_, cookie) = app.login(1, "Ani").await;
    let cases = [
        (Method::PATCH, "/api/me", Some("text/plain"), "{}"),
        (Method::PATCH, "/api/me", None, ""),
        (Method::POST, "/api/auth/logout", None, ""),
        (Method::PUT, "/api/me/active-group", Some("text/plain"), "x"),
        (
            Method::POST,
            "/api/auth/dev-login",
            Some("application/x-www-form-urlencoded"),
            "telegram_id=1&name=a",
        ),
    ];
    for (method, path, ct, body) in cases {
        let (status, _, resp) = app
            .request_raw(method.clone(), path, body, ct, Some(&cookie))
            .await;
        assert_eq!(
            status,
            StatusCode::UNSUPPORTED_MEDIA_TYPE,
            "{method} {path}"
        );
        assert_eq!(resp["error"], "validation");
    }
    // json with a charset parameter is fine
    let (status, _, _) = app
        .request_raw(
            Method::PATCH,
            "/api/me",
            r#"{"display_name":"Zed"}"#,
            Some("application/json; charset=utf-8"),
            Some(&cookie),
        )
        .await;
    assert_eq!(status, StatusCode::OK);
    // GET is not affected
    let (status, _) = app
        .request(Method::GET, "/api/me", None, Some(&cookie))
        .await;
    assert_eq!(status, StatusCode::OK);
}

#[sqlx::test(migrations = "./migrations")]
async fn patch_me_timezone_auto_flag(pool: PgPool) {
    let app = TestApp::new(pool).await;
    let (_, cookie) = app.login(1, "Ani").await;
    // A device sync changes the zone but keeps it automatic.
    let (status, body) = app
        .request(
            Method::PATCH,
            "/api/me",
            Some(json!({"timezone": "Asia/Makassar"})),
            Some(&cookie),
        )
        .await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!(body["timezone"], "Asia/Makassar");
    assert_eq!(body["timezone_auto"], true);
    // Picking a zone by hand turns it off.
    let (_, body) = app
        .request(
            Method::PATCH,
            "/api/me",
            Some(json!({"timezone": "Asia/Jayapura", "timezone_auto": false})),
            Some(&cookie),
        )
        .await;
    assert_eq!(body["timezone"], "Asia/Jayapura");
    assert_eq!(body["timezone_auto"], false);
}

#[sqlx::test(migrations = "./migrations")]
async fn patch_me_updates_period_start_day(pool: PgPool) {
    let app = TestApp::new(pool).await;
    let (_, cookie) = app.login(1, "Ani").await;
    let (status, body) = app
        .request(
            Method::PATCH,
            "/api/me",
            Some(json!({"period_start_day": 25, "timezone": "Asia/Makassar", "display_name": "Ani B"})),
            Some(&cookie),
        )
        .await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!(body["period_start_day"], 25);
    assert_eq!(body["timezone"], "Asia/Makassar");
    assert_eq!(body["display_name"], "Ani B");

    let (status, body) = app
        .request(
            Method::PATCH,
            "/api/me",
            Some(json!({"period_start_day": 31})),
            Some(&cookie),
        )
        .await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!(body["period_start_day"], 31);

    let (status, body) = app
        .request(
            Method::PATCH,
            "/api/me",
            Some(json!({"period_start_day": 32})),
            Some(&cookie),
        )
        .await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(body["error"], "validation");

    // malformed bodies are validation errors in the API error format
    let (status, _, body) = app
        .request_raw(
            Method::PATCH,
            "/api/me",
            "{not json",
            Some("application/json"),
            Some(&cookie),
        )
        .await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(body["error"], "validation");

    let (_, me) = app
        .request(Method::GET, "/api/me", None, Some(&cookie))
        .await;
    assert_eq!(me["period_start_day"], 31);
}

#[sqlx::test(migrations = "./migrations")]
async fn switch_active_group_non_member_404(pool: PgPool) {
    let app = TestApp::new(pool).await;
    let (_, cookie) = app.login(1, "Ani").await;
    let (_, other_cookie) = app.login(2, "Budi").await;
    let (_, shared) = app
        .request(Method::GET, "/api/me", None, Some(&other_cookie))
        .await;
    let other_group = shared["active_group_id"].as_i64().unwrap();

    let (status, body) = app
        .request(
            Method::PUT,
            "/api/me/active-group",
            Some(json!({"group_id": other_group})),
            Some(&cookie),
        )
        .await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    assert_eq!(body["error"], "not_found");

    let (_, me) = app
        .request(Method::GET, "/api/me", None, Some(&cookie))
        .await;
    let own = me["groups"][0]["id"].as_i64().unwrap();
    assert_ne!(own, other_group);
    assert_eq!(me["active_group_id"], own);
    let (status, body) = app
        .request(
            Method::PUT,
            "/api/me/active-group",
            Some(json!({"group_id": own})),
            Some(&cookie),
        )
        .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["active_group_id"], own);
}

#[sqlx::test(migrations = "./migrations")]
async fn dev_login_disabled_404_for_any_request_shape(pool: PgPool) {
    let mut config = Config::for_tests("postgres://unused");
    config.dev_login = false;
    let app = TestApp::with_config(pool, config).await;
    for (body, ct) in [
        ("{not json", Some("application/json")),
        ("{}", Some("application/json")),
        ("telegram_id=1&name=a", Some("text/plain")),
        ("", None),
    ] {
        let (status, headers, _) = app
            .request_raw(Method::POST, "/api/auth/dev-login", body, ct, None)
            .await;
        assert_eq!(status, StatusCode::NOT_FOUND, "body {body:?} ct {ct:?}");
        assert!(headers.get(header::SET_COOKIE).is_none());
    }
}

#[sqlx::test(migrations = "./migrations")]
async fn dev_login_blank_name_422(pool: PgPool) {
    let app = TestApp::new(pool.clone()).await;
    let (status, body) = app
        .request(
            Method::POST,
            "/api/auth/dev-login",
            Some(json!({"telegram_id": 5, "name": "   "})),
            None,
        )
        .await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(body["error"], "validation");
    let n: i64 = sqlx::query_scalar("SELECT count(*) FROM users")
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(n, 0);
}

#[sqlx::test(migrations = "./migrations")]
async fn logout_clears_cookie_even_if_session_delete_fails(pool: PgPool) {
    let app = TestApp::new(pool.clone()).await;
    // Make deleting sessions fail.
    sqlx::query(
        "CREATE FUNCTION fail_delete() RETURNS trigger AS $$ BEGIN RAISE EXCEPTION 'boom'; END; $$ LANGUAGE plpgsql",
    )
    .execute(&pool)
    .await
    .unwrap();
    sqlx::query("CREATE TRIGGER no_delete BEFORE DELETE ON sessions FOR EACH ROW EXECUTE FUNCTION fail_delete()")
        .execute(&pool)
        .await
        .unwrap();
    let (_, cookie) = app.login(1, "Ani").await;
    let (status, headers, _) = app
        .request_full(Method::POST, "/api/auth/logout", None, Some(&cookie))
        .await;
    assert_eq!(status, StatusCode::NO_CONTENT);
    let set = headers.get(header::SET_COOKIE).unwrap().to_str().unwrap();
    assert!(set.contains("Max-Age=0"), "{set}");
}

#[sqlx::test(migrations = "./migrations")]
async fn new_accounts_start_the_setup_guide_once(pool: PgPool) {
    let app = TestApp::new(pool).await;
    let (_, cookie) = app.login(7070, "Baru").await;
    let (_, me) = app
        .request(Method::GET, "/api/me", None, Some(&cookie))
        .await;
    assert_eq!(me["onboarded"], false);
    let (s, me) = app
        .request(Method::POST, "/api/me/onboarding", None, Some(&cookie))
        .await;
    assert_eq!(s, StatusCode::OK);
    assert_eq!(me["onboarded"], true);
    let (_, me) = app
        .request(Method::GET, "/api/me", None, Some(&cookie))
        .await;
    assert_eq!(me["onboarded"], true);
}

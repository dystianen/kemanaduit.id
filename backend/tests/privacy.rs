mod common;

use axum::http::{Method, StatusCode};
use cash_tracker::{
    crypto::Crypto,
    domain::{identity_migration, sessions, users},
};
use common::TestApp;
use serde_json::{json, Value};
use sqlx::{PgPool, Row};

const TG_ID: i64 = 987_654_321;
const NAME: &str = "Rahasia Kusuma";
const USERNAME: &str = "rahasia_k";

fn contains(hay: &[u8], needle: &[u8]) -> bool {
    hay.windows(needle.len()).any(|w| w == needle)
}

async fn column_exists(pool: &PgPool, table: &str, column: &str) -> bool {
    sqlx::query_scalar(
        "SELECT EXISTS (SELECT 1 FROM information_schema.columns \
         WHERE table_schema = current_schema() AND table_name = $1 AND column_name = $2)",
    )
    .bind(table)
    .bind(column)
    .fetch_one(pool)
    .await
    .unwrap()
}

/// Columns of `table` and their types, sorted.
async fn columns(pool: &PgPool, table: &str) -> Vec<(String, String)> {
    sqlx::query_as(
        "SELECT column_name::text, data_type::text FROM information_schema.columns \
         WHERE table_schema = current_schema() AND table_name = $1 ORDER BY column_name",
    )
    .bind(table)
    .fetch_all(pool)
    .await
    .unwrap()
}

/// Inserts a user the way the pre-encryption code did (plaintext only).
async fn old_shape_user(pool: &PgPool, name: &str, tg: Option<i64>, username: Option<&str>) -> i64 {
    sqlx::query_scalar(
        "INSERT INTO users (display_name, telegram_id, telegram_username) \
         VALUES ($1, $2, $3) RETURNING id",
    )
    .bind(name)
    .bind(tg)
    .bind(username)
    .fetch_one(pool)
    .await
    .unwrap()
}

#[sqlx::test(migrations = "./migrations")]
async fn identity_migration_encrypts_old_rows_and_drops_plaintext(pool: PgPool) {
    let crypto = Crypto::for_tests();
    // `#[sqlx::test]` applies the SQL migrations only, so the plaintext columns
    // still exist here: fill them like the old code did.
    assert!(column_exists(&pool, "users", "display_name").await);
    let a = old_shape_user(&pool, "Anto Lama", Some(920_101), Some("anto_old")).await;
    let b = old_shape_user(&pool, "Budi Lama", Some(920_102), None).await;
    let web_only = old_shape_user(&pool, "Tanpa Telegram", None, None).await;
    let gid: i64 = sqlx::query_scalar(
        "INSERT INTO groups (name, is_personal, owner_id) VALUES ('Rumah', false, $1) RETURNING id",
    )
    .bind(a)
    .fetch_one(&pool)
    .await
    .unwrap();
    sqlx::query("UPDATE users SET active_group_id = $1")
        .bind(gid)
        .execute(&pool)
        .await
        .unwrap();
    sqlx::query(
        "INSERT INTO group_invites (token, group_id, created_by, label, expires_at) VALUES \
         ('tok-a', $1, $2, 'sepupu', now() + interval '1 day'), \
         ('tok-b', $1, $2, NULL, now() + interval '1 day')",
    )
    .bind(gid)
    .bind(a)
    .execute(&pool)
    .await
    .unwrap();

    let stats = identity_migration::run(&pool, &crypto).await.unwrap();
    assert!(stats.ran);
    assert_eq!((stats.users, stats.invites), (3, 1));

    // Plaintext columns are gone; display_name_enc is now NOT NULL.
    for col in ["display_name", "telegram_username", "telegram_id"] {
        assert!(!column_exists(&pool, "users", col).await, "{col}");
    }
    assert!(!column_exists(&pool, "group_invites", "label").await);
    let nullable: String = sqlx::query_scalar(
        "SELECT is_nullable::text FROM information_schema.columns \
         WHERE table_schema = current_schema() AND table_name = 'users' \
         AND column_name = 'display_name_enc'",
    )
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(nullable, "NO");

    // Values decrypt back, and lookup by Telegram id goes through the blind index.
    let ua = users::get(&pool, &crypto, a).await.unwrap();
    assert_eq!(ua.display_name, "Anto Lama");
    assert_eq!(ua.telegram_id, Some(920_101));
    assert_eq!(ua.telegram_username.as_deref(), Some("anto_old"));
    let ub = users::find_by_telegram_id(&pool, &crypto, 920_102)
        .await
        .unwrap()
        .unwrap();
    assert_eq!((ub.id, ub.display_name.as_str()), (b, "Budi Lama"));
    assert_eq!(ub.telegram_username, None);
    let uw = users::get(&pool, &crypto, web_only).await.unwrap();
    assert_eq!(
        (uw.display_name.as_str(), uw.telegram_id),
        ("Tanpa Telegram", None)
    );

    let labels: Vec<(String, Option<Vec<u8>>)> =
        sqlx::query_as("SELECT token, label_enc FROM group_invites ORDER BY token")
            .fetch_all(&pool)
            .await
            .unwrap();
    assert_eq!(
        crypto.decrypt(labels[0].1.as_deref().unwrap()).unwrap(),
        "sepupu"
    );
    assert_eq!(labels[1].1, None);

    // The same Telegram id from the bot finds the migrated account, not a new one.
    let (again, created) = users::upsert_from_telegram(
        &pool,
        &crypto,
        &users::TelegramIdentity {
            id: 920_101,
            first_name: "Nama Baru".into(),
            last_name: None,
            username: Some("anto_old".into()),
            language_code: None,
        },
    )
    .await
    .unwrap();
    assert!(!created);
    assert_eq!((again.id, again.display_name.as_str()), (a, "Anto Lama"));

    // Second run is a no-op and leaves the data alone.
    let before: Vec<Vec<u8>> = sqlx::query_scalar("SELECT display_name_enc FROM users ORDER BY id")
        .fetch_all(&pool)
        .await
        .unwrap();
    let stats = identity_migration::run(&pool, &crypto).await.unwrap();
    assert!(!stats.ran);
    assert_eq!((stats.users, stats.invites), (0, 0));
    let after: Vec<Vec<u8>> = sqlx::query_scalar("SELECT display_name_enc FROM users ORDER BY id")
        .fetch_all(&pool)
        .await
        .unwrap();
    assert_eq!(before, after);
}

#[sqlx::test(migrations = "./migrations")]
async fn identity_is_not_stored_in_plaintext(pool: PgPool) {
    let crypto = Crypto::for_tests();
    // Bring the schema to its production shape (plaintext columns dropped).
    identity_migration::run(&pool, &crypto).await.unwrap();
    let app = TestApp::new(pool.clone()).await;

    app.send_update(json!({
        "update_id": 1,
        "message": {
            "message_id": 1,
            "from": {"id": TG_ID, "first_name": "Rahasia", "last_name": "Kusuma", "username": USERNAME},
            "chat": {"id": TG_ID, "type": "private"},
            "text": "/start",
            "date": 0
        }
    }))
    .await;
    app.bot.take();

    let user = users::find_by_telegram_id(&pool, &crypto, TG_ID)
        .await
        .unwrap()
        .expect("user created by /start");

    // The whole row as text (bytea renders as hex) holds none of the identity.
    let row_text: String = sqlx::query_scalar("SELECT u::text FROM users u WHERE id = $1")
        .bind(user.id)
        .fetch_one(&pool)
        .await
        .unwrap();
    for needle in [NAME, "Rahasia", "Kusuma", USERNAME, &TG_ID.to_string()] {
        assert!(!row_text.contains(needle), "row text leaks {needle}");
    }
    // No bytea column contains the raw bytes either.
    let cols = columns(&pool, "users").await;
    for (name, ty) in &cols {
        assert!(
            !matches!(
                name.as_str(),
                "display_name" | "telegram_id" | "telegram_username"
            ),
            "plaintext column {name} still exists"
        );
        if ty != "bytea" {
            continue;
        }
        let row = sqlx::query(&format!("SELECT {name} FROM users WHERE id = $1"))
            .bind(user.id)
            .fetch_one(&pool)
            .await
            .unwrap();
        let bytes: Option<Vec<u8>> = row.get(0);
        let bytes = bytes.unwrap_or_default();
        for needle in [
            NAME.as_bytes(),
            b"Rahasia",
            USERNAME.as_bytes(),
            TG_ID.to_string().as_bytes(),
            &TG_ID.to_be_bytes(),
            &TG_ID.to_le_bytes(),
        ] {
            assert!(!contains(&bytes, needle), "{name} leaks plaintext");
        }
    }
    let enc: (Vec<u8>, Option<Vec<u8>>, Vec<u8>) = sqlx::query_as(
        "SELECT display_name_enc, telegram_username_enc, telegram_id_enc FROM users WHERE id = $1",
    )
    .bind(user.id)
    .fetch_one(&pool)
    .await
    .unwrap();
    // Even with the keys the full name can't be read back: only the masked
    // form is stored, and the Telegram username not at all.
    let masked = cash_tracker::domain::name_privacy::mask_name(NAME);
    assert_eq!(crypto.decrypt(&enc.0).unwrap(), masked);
    assert!(!masked.contains("Rahasia") && !masked.contains("Kusuma"));
    assert_eq!(enc.1, None);
    assert_eq!(crypto.decrypt(&enc.2).unwrap(), TG_ID.to_string());

    // The API shows the masked name.
    let token = sessions::create(&pool, user.id).await.unwrap();
    let cookie = format!("ct_session={token}");
    let (st, me) = app
        .request(Method::GET, "/api/me", None, Some(&cookie))
        .await;
    assert_eq!(st, StatusCode::OK, "{me}");
    assert_eq!(me["display_name"], masked);
    assert_eq!(me["telegram_username"], Value::Null);

    // Shared group: invite label stored encrypted, members list shows names.
    let (st, g) = app
        .request(
            Method::POST,
            "/api/groups",
            Some(json!({"name": "Rumah"})),
            Some(&cookie),
        )
        .await;
    assert_eq!(st, StatusCode::CREATED, "{g}");
    let gid = g["id"].as_i64().unwrap();
    let (st, inv) = app
        .request(
            Method::POST,
            &format!("/api/groups/{gid}/invites"),
            Some(json!({"label": "Sepupu Rahasia"})),
            Some(&cookie),
        )
        .await;
    assert_eq!(st, StatusCode::CREATED, "{inv}");
    assert_eq!(inv["label"], "Sepupu Rahasia");
    let invite_text: String =
        sqlx::query_scalar("SELECT i::text FROM group_invites i WHERE group_id = $1")
            .bind(gid)
            .fetch_one(&pool)
            .await
            .unwrap();
    assert!(!invite_text.contains("Sepupu"));
    let token = inv["token"].as_str().unwrap();
    let (st, pv) = app
        .request(Method::GET, &format!("/api/invites/{token}"), None, None)
        .await;
    assert_eq!(st, StatusCode::OK, "{pv}");
    assert_eq!(pv["inviter_name"], masked);

    let (_, cookie_b) = app.login(555_001, "Budi").await;
    let (st, _) = app
        .request(
            Method::POST,
            &format!("/api/invites/{token}/accept"),
            Some(json!({})),
            Some(&cookie_b),
        )
        .await;
    assert_eq!(st, StatusCode::OK);
    let (st, members) = app
        .request(
            Method::GET,
            &format!("/api/groups/{gid}/members"),
            None,
            Some(&cookie_b),
        )
        .await;
    assert_eq!(st, StatusCode::OK, "{members}");
    let names: Vec<&str> = members
        .as_array()
        .unwrap()
        .iter()
        .map(|m| m["display_name"].as_str().unwrap())
        .collect();
    assert_eq!(names, [masked.as_str(), "Budi"]);
}

#[sqlx::test(migrations = "./migrations")]
async fn raw_message_text_is_not_stored(pool: PgPool) {
    let app = TestApp::new(pool.clone()).await;
    app.send_update(common::tg_text(1, 4242, "/start")).await;
    app.send_update(common::tg_text(2, 4242, "kopi 18rb")).await;
    let (n, with_raw): (i64, i64) =
        sqlx::query_as("SELECT count(*), count(raw_text) FROM transactions")
            .fetch_one(&pool)
            .await
            .unwrap();
    assert_eq!((n, with_raw), (1, 0));
}

#[sqlx::test(migrations = "./migrations")]
async fn key_check_accepts_same_keys_and_refuses_wrong_ones(pool: PgPool) {
    use cash_tracker::crypto::{test_encryption_key, test_index_key, SecretKey};
    use cash_tracker::domain::key_check::{self, KeyCheck, MISMATCH};

    let right = Crypto::for_tests();
    assert_eq!(
        key_check::ensure(&pool, &right).await.unwrap(),
        KeyCheck::Created
    );
    // Restart with the same keys.
    assert_eq!(
        key_check::ensure(&pool, &right).await.unwrap(),
        KeyCheck::Verified
    );

    let other = SecretKey::from_bytes(*b"0123456789abcdef0123456789abcdef");
    let wrong_enc = Crypto::new(&other, &test_index_key());
    let wrong_idx = Crypto::new(&test_encryption_key(), &other);
    for wrong in [&wrong_enc, &wrong_idx] {
        let err = key_check::ensure(&pool, wrong).await.unwrap_err();
        assert_eq!(err.to_string(), MISMATCH);
    }
    assert_eq!(
        key_check::ensure(&pool, &right).await.unwrap(),
        KeyCheck::Verified
    );
}

#[sqlx::test(migrations = "./migrations")]
async fn key_check_refuses_wrong_key_for_existing_data_without_canary(pool: PgPool) {
    use cash_tracker::crypto::{test_index_key, SecretKey};
    use cash_tracker::domain::key_check::{self, MISMATCH};

    // Data encrypted before the canary existed (upgrade from the first release).
    let app = TestApp::new(pool.clone()).await;
    app.login(1, "Anto").await;
    sqlx::query("DELETE FROM app_meta")
        .execute(&pool)
        .await
        .unwrap();

    let other = SecretKey::from_bytes(*b"0123456789abcdef0123456789abcdef");
    let wrong = Crypto::new(&other, &test_index_key());
    let err = key_check::ensure(&pool, &wrong).await.unwrap_err();
    assert_eq!(err.to_string(), MISMATCH);
    let n: i64 = sqlx::query_scalar("SELECT count(*) FROM app_meta")
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(n, 0, "no canary written for wrong keys");
    key_check::ensure(&pool, &Crypto::for_tests())
        .await
        .unwrap();
}

#[sqlx::test(migrations = "./migrations")]
async fn pending_prompt_payload_has_no_message_text(pool: PgPool) {
    let app = TestApp::new(pool.clone()).await;
    app.send_update(common::tg_text(1, 4242, "/start")).await;
    // No category matches, so the bot stores a pending category prompt.
    app.send_update(common::tg_text(2, 4242, "zqxj rahasia 18rb"))
        .await;
    let payloads: Vec<serde_json::Value> =
        sqlx::query_scalar("SELECT payload FROM pending_prompts")
            .fetch_all(&pool)
            .await
            .unwrap();
    assert_eq!(payloads.len(), 1);
    assert!(payloads[0]["tx"].get("raw").is_none(), "{}", payloads[0]);
    assert!(!payloads[0].to_string().contains("18rb"));
}

#[sqlx::test(migrations = "./migrations")]
async fn identity_migration_vacuums_only_when_it_dropped_columns(pool: PgPool) {
    let crypto = Crypto::for_tests();
    let first = identity_migration::run(&pool, &crypto).await.unwrap();
    assert!(first.ran && first.vacuumed);
    let second = identity_migration::run(&pool, &crypto).await.unwrap();
    assert!(!second.ran && !second.vacuumed);
}

#[sqlx::test(migrations = "./migrations")]
async fn startup_pass_masks_old_names_but_keeps_chosen_ones(pool: PgPool) {
    let app = TestApp::new(pool.clone()).await;
    let crypto = Crypto::for_tests();
    let (old, _) = app.login(910_001, "Rahasia Kusuma").await;
    let (_, cookie) = app.login(910_002, "Budi Santoso").await;
    let (st, _) = app
        .request(
            Method::PATCH,
            "/api/me",
            Some(json!({"display_name": "Papa"})),
            Some(&cookie),
        )
        .await;
    assert_eq!(st, StatusCode::OK);

    let changed = cash_tracker::domain::name_privacy::run(&pool, &crypto)
        .await
        .unwrap();
    assert_eq!(changed, 1);
    let name = |id: i64| {
        let pool = pool.clone();
        async move {
            users::get(&pool, &Crypto::for_tests(), id)
                .await
                .unwrap()
                .display_name
        }
    };
    assert_eq!(name(old.id).await, "Ra*** Ku***");
    let papa: Vec<String> = sqlx::query_scalar("SELECT id::text FROM users WHERE id <> $1")
        .bind(old.id)
        .fetch_all(&pool)
        .await
        .unwrap();
    assert_eq!(
        name(papa[0].parse().unwrap()).await,
        "Papa",
        "a typed name is kept"
    );
    assert_eq!(
        cash_tracker::domain::name_privacy::run(&pool, &crypto)
            .await
            .unwrap(),
        0,
        "idempotent"
    );
}

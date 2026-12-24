mod common;

use std::collections::HashSet;

use cash_tracker::domain::groups::{self, GroupSummary};
use cash_tracker::domain::seed::DEFAULT_CATEGORIES;
use cash_tracker::domain::types::Role;
use cash_tracker::domain::users::{self, ProfilePatch, TelegramIdentity, User};
use cash_tracker::error::AppError;
use sqlx::PgPool;

fn ident(id: i64, name: &str) -> TelegramIdentity {
    TelegramIdentity {
        id,
        first_name: name.to_string(),
        last_name: None,
        username: Some(format!("{}_tg", name.to_lowercase())),
        language_code: None,
    }
}

async fn mk_user(pool: &PgPool, id: i64, name: &str) -> User {
    users::upsert_from_telegram(
        pool,
        &cash_tracker::crypto::Crypto::for_tests(),
        &ident(id, name),
    )
    .await
    .unwrap()
    .0
}

async fn add_member(pool: &PgPool, g: i64, u: i64) {
    sqlx::query("INSERT INTO group_members (group_id, user_id, role) VALUES ($1, $2, 'member')")
        .bind(g)
        .bind(u)
        .execute(pool)
        .await
        .unwrap();
}

async fn shared_group(pool: &PgPool) -> (User, User, User, GroupSummary) {
    let a = mk_user(pool, 1, "Anto").await;
    let b = mk_user(pool, 2, "Budi").await;
    let c = mk_user(pool, 3, "Cici").await;
    let g = groups::create_shared(pool, a.id, "Rumah").await.unwrap();
    add_member(pool, g.id, b.id).await;
    add_member(pool, g.id, c.id).await;
    (a, b, c, g)
}

#[sqlx::test(migrations = "./migrations")]
async fn new_telegram_user_gets_personal_group_and_seed(pool: PgPool) {
    common::identity_schema(&pool).await;
    let (user, created) = users::upsert_from_telegram(
        &pool,
        &cash_tracker::crypto::Crypto::for_tests(),
        &ident(10, "Dewi"),
    )
    .await
    .unwrap();
    assert!(created);
    assert_eq!(user.display_name, "Dewi");
    let gs = groups::list_for_user(&pool, user.id).await.unwrap();
    assert_eq!(gs.len(), 1);
    assert!(gs[0].is_personal);
    assert_eq!(gs[0].name, "Personal");
    assert_eq!(gs[0].role, Role::Owner);
    assert_eq!(gs[0].member_count, 1);
    assert_eq!(user.active_group_id, gs[0].id);

    let cats: i64 = sqlx::query_scalar("SELECT count(*) FROM categories WHERE group_id = $1")
        .bind(gs[0].id)
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(cats, 14);
    let (name, kind, aliases, def): (String, String, Vec<String>, bool) =
        sqlx::query_as("SELECT name, kind, aliases, is_default FROM wallets WHERE group_id = $1")
            .bind(gs[0].id)
            .fetch_one(&pool)
            .await
            .unwrap();
    assert_eq!(name, "Tunai");
    assert_eq!(kind, "cash");
    assert_eq!(aliases, vec!["tunai", "cash"]);
    assert!(def);
}

#[sqlx::test(migrations = "./migrations")]
async fn upsert_is_idempotent(pool: PgPool) {
    common::identity_schema(&pool).await;
    let (u1, c1) = users::upsert_from_telegram(
        &pool,
        &cash_tracker::crypto::Crypto::for_tests(),
        &ident(10, "Dewi"),
    )
    .await
    .unwrap();
    let mut again = ident(10, "Dewi");
    again.username = Some("new_name".into());
    let (u2, c2) =
        users::upsert_from_telegram(&pool, &cash_tracker::crypto::Crypto::for_tests(), &again)
            .await
            .unwrap();
    assert!(c1 && !c2);
    assert_eq!(u1.id, u2.id);
    assert_eq!(u2.telegram_username.as_deref(), Some("new_name"));
    let n: i64 = sqlx::query_scalar("SELECT count(*) FROM users")
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(n, 1);
    assert!(
        users::find_by_telegram_id(&pool, &cash_tracker::crypto::Crypto::for_tests(), 10)
            .await
            .unwrap()
            .is_some()
    );
    assert!(
        users::find_by_telegram_id(&pool, &cash_tracker::crypto::Crypto::for_tests(), 99)
            .await
            .unwrap()
            .is_none()
    );
}

#[test]
fn seed_keywords_unique() {
    assert_eq!(DEFAULT_CATEGORIES.len(), 14);
    let mut seen = HashSet::new();
    for c in DEFAULT_CATEGORIES {
        for k in c.keywords {
            assert!(seen.insert(*k), "duplicate keyword {k}");
        }
    }
}

#[sqlx::test(migrations = "./migrations")]
async fn display_name_combines_and_truncates(pool: PgPool) {
    common::identity_schema(&pool).await;
    let mut i = ident(5, "Budi");
    i.last_name = Some("Santoso".into());
    let (u, _) = users::upsert_from_telegram(&pool, &cash_tracker::crypto::Crypto::for_tests(), &i)
        .await
        .unwrap();
    assert_eq!(u.display_name, "Budi Santoso");
    let mut long = ident(6, &"x".repeat(100));
    long.last_name = None;
    let (u, _) =
        users::upsert_from_telegram(&pool, &cash_tracker::crypto::Crypto::for_tests(), &long)
            .await
            .unwrap();
    assert_eq!(u.display_name.chars().count(), 64);
}

#[sqlx::test(migrations = "./migrations")]
async fn member_cannot_remove_other(pool: PgPool) {
    common::identity_schema(&pool).await;
    let (_a, b, c, g) = shared_group(&pool).await;
    let r = groups::remove_member(&pool, g.id, b.id, c.id).await;
    assert!(matches!(r, Err(AppError::Forbidden)));
}

#[sqlx::test(migrations = "./migrations")]
async fn owner_cannot_leave(pool: PgPool) {
    common::identity_schema(&pool).await;
    let (a, _b, _c, g) = shared_group(&pool).await;
    let r = groups::remove_member(&pool, g.id, a.id, a.id).await;
    match r {
        Err(AppError::Validation(m)) => {
            assert_eq!(
                m.render(cash_tracker::i18n::Lang::Id),
                "Owner tidak bisa keluar dari grupnya sendiri."
            )
        }
        other => panic!("expected Validation, got {other:?}"),
    }
}

#[sqlx::test(migrations = "./migrations")]
async fn owner_can_remove_member_and_member_can_leave(pool: PgPool) {
    common::identity_schema(&pool).await;
    let (a, b, c, g) = shared_group(&pool).await;
    groups::remove_member(&pool, g.id, a.id, b.id)
        .await
        .unwrap();
    groups::remove_member(&pool, g.id, c.id, c.id)
        .await
        .unwrap();
    let members = groups::list_members(&pool, &cash_tracker::crypto::Crypto::for_tests(), g.id)
        .await
        .unwrap();
    assert_eq!(members.len(), 1);
    assert_eq!(members[0].user_id, a.id);
    assert_eq!(members[0].role, Role::Owner);
}

#[sqlx::test(migrations = "./migrations")]
async fn leaving_resets_active_group(pool: PgPool) {
    common::identity_schema(&pool).await;
    let (_a, b, _c, g) = shared_group(&pool).await;
    users::set_active_group(&pool, b.id, g.id).await.unwrap();
    assert_eq!(
        users::get(&pool, &cash_tracker::crypto::Crypto::for_tests(), b.id)
            .await
            .unwrap()
            .active_group_id,
        g.id
    );
    groups::remove_member(&pool, g.id, b.id, b.id)
        .await
        .unwrap();
    let personal = b.active_group_id;
    assert_eq!(
        users::get(&pool, &cash_tracker::crypto::Crypto::for_tests(), b.id)
            .await
            .unwrap()
            .active_group_id,
        personal
    );
    assert_ne!(personal, g.id);
}

#[sqlx::test(migrations = "./migrations")]
async fn set_active_group_non_member(pool: PgPool) {
    common::identity_schema(&pool).await;
    let a = mk_user(&pool, 1, "Anto").await;
    let b = mk_user(&pool, 2, "Budi").await;
    let r = users::set_active_group(&pool, b.id, a.active_group_id).await;
    assert!(matches!(r, Err(AppError::NotFound)));
}

#[sqlx::test(migrations = "./migrations")]
async fn profile_validation(pool: PgPool) {
    common::identity_schema(&pool).await;
    let a = mk_user(&pool, 1, "Anto").await;
    let r = users::update_profile(
        &pool,
        &cash_tracker::crypto::Crypto::for_tests(),
        a.id,
        ProfilePatch {
            period_start_day: Some(32),
            ..Default::default()
        },
    )
    .await;
    assert!(matches!(r, Err(AppError::Validation(_))));
    let r = users::update_profile(
        &pool,
        &cash_tracker::crypto::Crypto::for_tests(),
        a.id,
        ProfilePatch {
            timezone: Some("Mars/Base".into()),
            ..Default::default()
        },
    )
    .await;
    assert!(matches!(r, Err(AppError::Validation(_))));
    let r = users::update_profile(
        &pool,
        &cash_tracker::crypto::Crypto::for_tests(),
        a.id,
        ProfilePatch {
            display_name: Some("".into()),
            ..Default::default()
        },
    )
    .await;
    assert!(matches!(r, Err(AppError::Validation(_))));
    let ok = users::update_profile(
        &pool,
        &cash_tracker::crypto::Crypto::for_tests(),
        a.id,
        ProfilePatch {
            display_name: Some("Baru".into()),
            timezone: Some("Asia/Makassar".into()),
            period_start_day: Some(25),
            ..Default::default()
        },
    )
    .await
    .unwrap();
    assert_eq!(ok.display_name, "Baru");
    assert_eq!(ok.timezone, "Asia/Makassar");
    assert_eq!(ok.period_start_day, 25);
}

#[sqlx::test(migrations = "./migrations")]
async fn group_listing_order_and_authz(pool: PgPool) {
    common::identity_schema(&pool).await;
    let a = mk_user(&pool, 1, "Anto").await;
    let b = mk_user(&pool, 2, "Budi").await;
    let g1 = groups::create_shared(&pool, a.id, "Zeta").await.unwrap();
    groups::create_shared(&pool, a.id, "Alfa").await.unwrap();
    let names: Vec<_> = groups::list_for_user(&pool, a.id)
        .await
        .unwrap()
        .into_iter()
        .map(|g| g.name)
        .collect();
    assert_eq!(names, vec!["Personal", "Alfa", "Zeta"]);
    assert!(matches!(
        groups::require_member(&pool, g1.id, b.id).await,
        Err(AppError::NotFound)
    ));
    assert_eq!(
        groups::require_member(&pool, g1.id, a.id).await.unwrap(),
        Role::Owner
    );
    add_member(&pool, g1.id, b.id).await;
    assert!(matches!(
        groups::require_owner(&pool, g1.id, b.id).await,
        Err(AppError::Forbidden)
    ));
    groups::require_owner(&pool, g1.id, a.id).await.unwrap();
    let r = groups::rename(&pool, g1.id, "Baru").await.unwrap();
    assert_eq!(r.name, "Baru");
    assert_eq!(r.member_count, 2);
    let cats: i64 = sqlx::query_scalar("SELECT count(*) FROM categories WHERE group_id = $1")
        .bind(g1.id)
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(cats, 14);
}

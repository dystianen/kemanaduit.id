use std::sync::Arc;

use anyhow::Context;
use cash_tracker::{
    build_app,
    config::{Config, TelegramMode},
    crypto::Crypto,
    domain::{identity_migration, key_check, maintenance, name_privacy},
    state::AppState,
    telegram::{
        client::{BotApi, HttpBotApi, NoopBotApi},
        notify, polling,
    },
};
use sqlx::postgres::PgPoolOptions;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    // `cash-tracker vapid-keys`: print a new Web Push key pair for .env and exit.
    if std::env::args().nth(1).as_deref() == Some("vapid-keys") {
        let (private, public) = cash_tracker::push::VapidKeys::generate();
        println!("VAPID_PRIVATE_KEY={private}");
        println!("# public key (sent to browsers via /api/config): {public}");
        return Ok(());
    }
    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| tracing_subscriber::EnvFilter::new("info")),
        )
        .init();

    let config = Config::from_env()?;
    let pool = PgPoolOptions::new()
        .max_connections(10)
        .connect(&config.database_url)
        .await
        .context("connect to database")?;
    sqlx::migrate!()
        .run(&pool)
        .await
        .context("run migrations")?;
    let crypto = Arc::new(Crypto::new(
        &config.data_encryption_key,
        &config.data_index_key,
    ));
    let check = key_check::ensure(&pool, &crypto)
        .await
        .context("encryption key check")?;
    tracing::info!(?check, "encryption key check passed");
    let stats = identity_migration::run(&pool, &crypto)
        .await
        .context("identity encryption migration")?;
    if stats.ran {
        tracing::info!(
            users = stats.users,
            invites = stats.invites,
            "identity migration: encrypted account identity and dropped plaintext columns"
        );
        if stats.vacuumed {
            tracing::info!(
                "identity migration: VACUUM FULL users, group_invites, transactions done"
            );
        }
    } else {
        tracing::info!("identity migration: already encrypted, nothing to do");
    }
    let masked = name_privacy::run(&pool, &crypto)
        .await
        .map_err(|e| anyhow::anyhow!("masking account names: {e:?}"))?;
    if masked > 0 {
        // Old row versions still hold the full (encrypted) names; rewrite the table.
        sqlx::query("VACUUM FULL users")
            .execute(&pool)
            .await
            .context("vacuum users after masking names")?;
        tracing::info!(users = masked, "masked account names and Google emails");
    }

    tokio::spawn(housekeeping(pool.clone()));

    let bind_addr = config.bind_addr.clone();
    let mode = config.telegram_mode;
    let bot: Arc<dyn BotApi> = if mode == TelegramMode::Off {
        Arc::new(NoopBotApi)
    } else {
        Arc::new(HttpBotApi::new(&config.bot_token))
    };
    let polling_api = (mode == TelegramMode::Polling).then(|| HttpBotApi::new(&config.bot_token));
    let receipts: Option<Arc<dyn cash_tracker::ai::ReceiptReader>> =
        config.gemini_api_key.clone().map(|key| {
            Arc::new(cash_tracker::ai::gemini::GeminiReader::new(
                key,
                &config.gemini_model,
            )) as Arc<dyn cash_tracker::ai::ReceiptReader>
        });
    tracing::info!(enabled = receipts.is_some(), "receipt scanning");
    let google = config.google_client_id.as_deref().map(|id| {
        Arc::new(cash_tracker::google::HttpGoogleVerifier::new(id))
            as Arc<dyn cash_tracker::google::GoogleVerifier>
    });
    tracing::info!(enabled = google.is_some(), "google sign-in");
    let push = match &config.vapid_private_key {
        Some(key) => {
            let keys = cash_tracker::push::VapidKeys::from_base64url(key.expose())?;
            let public_key = keys.public_key().to_string();
            let sender =
                cash_tracker::push::HttpPushSender::new(keys, config.vapid_subject.clone())?;
            Some(cash_tracker::push::Push {
                sender: Arc::new(sender),
                public_key,
            })
        }
        None => None,
    };
    tracing::info!(enabled = push.is_some(), "web push");
    let state = AppState {
        pool,
        config: Arc::new(config),
        crypto,
        bot,
        receipts,
        google,
        push,
        clock: Arc::new(chrono::Utc::now),
    };
    tokio::spawn(cash_tracker::telegram::recurring::run(state.clone()));
    // Daily reminders etc. go to Telegram and/or Web Push.
    if mode != TelegramMode::Off || state.push.is_some() {
        tokio::spawn(notify::run(state.clone()));
    }
    if let Some(api) = polling_api {
        tokio::spawn(polling::run(state.clone(), api));
    }
    let app = build_app(state);

    let listener = tokio::net::TcpListener::bind(&bind_addr)
        .await
        .with_context(|| format!("bind {bind_addr}"))?;
    tracing::info!("listening on {bind_addr}");
    axum::serve(listener, app).await?;
    Ok(())
}

/// Prunes stale rows on startup and then once a day.
async fn housekeeping(pool: sqlx::PgPool) {
    let mut every_day = tokio::time::interval(std::time::Duration::from_secs(24 * 60 * 60));
    loop {
        every_day.tick().await;
        match maintenance::prune(&pool).await {
            Ok(stats) => tracing::info!(?stats, "housekeeping done"),
            Err(e) => tracing::warn!("housekeeping failed: {e:?}"),
        }
    }
}

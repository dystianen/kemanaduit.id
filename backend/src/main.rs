use std::sync::Arc;

use anyhow::Context;
use cash_tracker::{
    build_app,
    config::{Config, TelegramMode},
    state::AppState,
    telegram::{
        client::{BotApi, HttpBotApi, NoopBotApi},
        polling,
    },
};
use sqlx::postgres::PgPoolOptions;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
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

    let bind_addr = config.bind_addr.clone();
    let mode = config.telegram_mode;
    let bot: Arc<dyn BotApi> = if mode == TelegramMode::Off {
        Arc::new(NoopBotApi)
    } else {
        Arc::new(HttpBotApi::new(&config.bot_token))
    };
    let polling_api = (mode == TelegramMode::Polling).then(|| HttpBotApi::new(&config.bot_token));
    let state = AppState {
        pool,
        config: Arc::new(config),
        bot,
        clock: Arc::new(chrono::Utc::now),
    };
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

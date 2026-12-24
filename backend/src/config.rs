use anyhow::{bail, Context};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TelegramMode {
    Webhook,
    Polling,
    Off,
}

#[derive(Debug, Clone)]
pub struct Config {
    pub database_url: String,
    pub bind_addr: String,
    pub public_url: String,
    pub bot_token: String,
    pub bot_username: String,
    pub webhook_secret: String,
    pub telegram_mode: TelegramMode,
    pub cookie_secure: bool,
    pub dev_login: bool,
}

fn env_or(key: &str, default: &str) -> String {
    std::env::var(key).unwrap_or_else(|_| default.to_string())
}

fn env_bool(key: &str, default: bool) -> anyhow::Result<bool> {
    match std::env::var(key) {
        Err(_) => Ok(default),
        Ok(v) => match v.trim().to_ascii_lowercase().as_str() {
            "true" | "1" => Ok(true),
            "false" | "0" => Ok(false),
            other => bail!("{key} must be true or false, got {other:?}"),
        },
    }
}

impl TelegramMode {
    pub fn parse(s: &str) -> anyhow::Result<TelegramMode> {
        match s.trim().to_ascii_lowercase().as_str() {
            "webhook" => Ok(TelegramMode::Webhook),
            "polling" => Ok(TelegramMode::Polling),
            "off" => Ok(TelegramMode::Off),
            other => bail!("TELEGRAM_MODE must be webhook|polling|off, got {other:?}"),
        }
    }
}

impl Config {
    pub fn from_env() -> anyhow::Result<Config> {
        let telegram_mode = TelegramMode::parse(&env_or("TELEGRAM_MODE", "off"))?;
        let config = Config {
            database_url: std::env::var("DATABASE_URL").context("DATABASE_URL is required")?,
            bind_addr: env_or("BIND_ADDR", "0.0.0.0:8080"),
            public_url: env_or("PUBLIC_URL", "http://localhost:5173"),
            bot_token: env_or("TELEGRAM_BOT_TOKEN", ""),
            bot_username: env_or("TELEGRAM_BOT_USERNAME", ""),
            webhook_secret: env_or("TELEGRAM_WEBHOOK_SECRET", ""),
            telegram_mode,
            cookie_secure: env_bool("COOKIE_SECURE", true)?,
            dev_login: env_bool("DEV_LOGIN", false)?,
        };
        if config.telegram_mode != TelegramMode::Off && config.bot_token.is_empty() {
            bail!("TELEGRAM_BOT_TOKEN is required unless TELEGRAM_MODE=off");
        }
        if config.telegram_mode == TelegramMode::Webhook && config.webhook_secret.is_empty() {
            bail!("TELEGRAM_WEBHOOK_SECRET is required when TELEGRAM_MODE=webhook");
        }
        Ok(config)
    }

    /// Config for integration tests: telegram off, dev login on, insecure cookies.
    pub fn for_tests(database_url: &str) -> Config {
        Config {
            database_url: database_url.to_string(),
            bind_addr: "127.0.0.1:0".to_string(),
            public_url: "http://localhost:5173".to_string(),
            bot_token: "test-token".to_string(),
            bot_username: "test_bot".to_string(),
            webhook_secret: "test-secret".to_string(),
            telegram_mode: TelegramMode::Off,
            cookie_secure: false,
            dev_login: true,
        }
    }
}

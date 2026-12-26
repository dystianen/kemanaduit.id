use anyhow::{bail, Context};

use crate::crypto::{self, SecretKey};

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
    /// OAuth client id for Google sign-in; `None` hides the option.
    pub google_client_id: Option<String>,
    /// `DATA_ENCRYPTION_KEY`: AES-256-GCM key for identity columns.
    pub data_encryption_key: SecretKey,
    /// `DATA_INDEX_KEY`: HMAC key for blind indexes.
    pub data_index_key: SecretKey,
    /// `GEMINI_API_KEY`: enables receipt scanning. `None` = feature off.
    pub gemini_api_key: Option<ApiKey>,
    /// `GEMINI_MODEL` (default `gemini-3.5-flash-lite`).
    pub gemini_model: String,
    /// `VAPID_PRIVATE_KEY`: enables Web Push (generate: `cash-tracker vapid-keys`).
    pub vapid_private_key: Option<ApiKey>,
    /// `VAPID_SUBJECT`: contact for push services (`mailto:` or `https:`); default `PUBLIC_URL`.
    pub vapid_subject: String,
}

/// A third-party API key; never printed by `Debug`.
#[derive(Clone, PartialEq, Eq)]
pub struct ApiKey(String);

impl ApiKey {
    pub fn new(v: impl Into<String>) -> ApiKey {
        ApiKey(v.into())
    }
    pub fn expose(&self) -> &str {
        &self.0
    }
}

impl std::fmt::Debug for ApiKey {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("ApiKey([redacted])")
    }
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

/// Both data keys are required: base64, 32 bytes each, and distinct.
pub fn parse_data_keys(
    encryption: Option<&str>,
    index: Option<&str>,
) -> anyhow::Result<(SecretKey, SecretKey)> {
    const HINT: &str = "generate one with: openssl rand -base64 32";
    let enc = encryption
        .filter(|v| !v.trim().is_empty())
        .with_context(|| format!("DATA_ENCRYPTION_KEY is required ({HINT})"))?;
    let idx = index
        .filter(|v| !v.trim().is_empty())
        .with_context(|| format!("DATA_INDEX_KEY is required ({HINT})"))?;
    let enc = SecretKey::from_base64("DATA_ENCRYPTION_KEY", enc)?;
    let idx = SecretKey::from_base64("DATA_INDEX_KEY", idx)?;
    for (name, key) in [("DATA_ENCRYPTION_KEY", &enc), ("DATA_INDEX_KEY", &idx)] {
        if key.is_weak() {
            bail!("{name} is a test key or a single repeated byte; {HINT}");
        }
    }
    if enc == idx {
        bail!("DATA_ENCRYPTION_KEY and DATA_INDEX_KEY must be different keys");
    }
    Ok((enc, idx))
}

impl Config {
    pub fn from_env() -> anyhow::Result<Config> {
        let telegram_mode = TelegramMode::parse(&env_or("TELEGRAM_MODE", "off"))?;
        let (data_encryption_key, data_index_key) = parse_data_keys(
            std::env::var("DATA_ENCRYPTION_KEY").ok().as_deref(),
            std::env::var("DATA_INDEX_KEY").ok().as_deref(),
        )?;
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
            google_client_id: std::env::var("GOOGLE_CLIENT_ID")
                .ok()
                .map(|k| k.trim().to_string())
                .filter(|k| !k.is_empty()),
            data_encryption_key,
            data_index_key,
            gemini_api_key: std::env::var("GEMINI_API_KEY")
                .ok()
                .map(|k| k.trim().to_string())
                .filter(|k| !k.is_empty())
                .map(ApiKey),
            gemini_model: env_or("GEMINI_MODEL", "gemini-3.5-flash-lite"),
            vapid_private_key: std::env::var("VAPID_PRIVATE_KEY")
                .ok()
                .map(|k| k.trim().to_string())
                .filter(|k| !k.is_empty())
                .map(ApiKey),
            vapid_subject: std::env::var("VAPID_SUBJECT")
                .ok()
                .map(|k| k.trim().to_string())
                .filter(|k| !k.is_empty())
                .unwrap_or_else(|| env_or("PUBLIC_URL", "http://localhost:5173")),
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
            google_client_id: Some("test-client".to_string()),
            data_encryption_key: crypto::test_encryption_key(),
            data_index_key: crypto::test_index_key(),
            gemini_api_key: None,
            gemini_model: "test-model".to_string(),
            vapid_private_key: None,
            vapid_subject: "mailto:test@example.com".to_string(),
        }
    }
}

#[cfg(test)]
mod tests {
    use base64::{engine::general_purpose::STANDARD, Engine};

    use super::*;

    #[test]
    fn data_keys_are_required_and_validated() {
        let key = |seed: u8| -> Vec<u8> { (0..32u8).map(|i| i.wrapping_mul(7) ^ seed).collect() };
        let a = STANDARD.encode(key(1));
        let b = STANDARD.encode(key(2));
        let short = STANDARD.encode(&key(1)[..31]);
        assert!(parse_data_keys(Some(&a), Some(&b)).is_ok());

        let err = |e: Option<&str>, i: Option<&str>| parse_data_keys(e, i).unwrap_err().to_string();
        assert!(err(None, Some(&b)).contains("DATA_ENCRYPTION_KEY is required"));
        assert!(err(Some(&a), None).contains("DATA_INDEX_KEY is required"));
        assert!(err(Some("  "), Some(&b)).contains("DATA_ENCRYPTION_KEY is required"));
        assert!(err(Some(&short), Some(&b)).contains("DATA_ENCRYPTION_KEY must decode to 32 bytes"));
        assert!(err(Some(&a), Some(&short)).contains("DATA_INDEX_KEY must decode to 32 bytes"));
        assert!(err(Some("%%%"), Some(&b)).contains("DATA_ENCRYPTION_KEY must be base64"));
        assert!(err(Some(&a), Some(&a)).contains("must be different"));
    }

    #[test]
    fn weak_and_test_keys_are_rejected() {
        let good = STANDARD.encode((0..32u8).collect::<Vec<_>>());
        let test_enc = STANDARD.encode([0x11u8; 32]);
        let test_idx = STANDARD.encode([0x22u8; 32]);
        let zeros = STANDARD.encode([0u8; 32]);
        let ff = STANDARD.encode([0xFFu8; 32]);
        let err = |e: &str, i: &str| parse_data_keys(Some(e), Some(i)).unwrap_err().to_string();
        assert!(err(&test_enc, &good).contains("DATA_ENCRYPTION_KEY is a test key"));
        assert!(err(&good, &test_idx).contains("DATA_INDEX_KEY is a test key"));
        assert!(err(&zeros, &good).contains("DATA_ENCRYPTION_KEY is a test key"));
        assert!(err(&good, &ff).contains("DATA_INDEX_KEY is a test key"));
        assert!(crate::crypto::test_encryption_key().is_weak());
        assert!(!SecretKey::from_base64("K", &good).unwrap().is_weak());
    }

    #[test]
    fn config_debug_redacts_keys() {
        let dbg = format!("{:?}", Config::for_tests("postgres://x"));
        assert!(dbg.contains("[redacted]"));
        assert!(!dbg.contains("17, 17"));
    }
}

use std::sync::Arc;

use chrono::{DateTime, Utc};
use sqlx::PgPool;

use crate::{
    ai::ReceiptReader, config::Config, crypto::Crypto, google::GoogleVerifier, push::Push,
    telegram::client::BotApi,
};

#[derive(Clone)]
pub struct AppState {
    pub pool: PgPool,
    pub config: Arc<Config>,
    pub crypto: Arc<Crypto>,
    pub bot: Arc<dyn BotApi>,
    /// Receipt scanning; `None` when `GEMINI_API_KEY` is not set.
    pub receipts: Option<Arc<dyn ReceiptReader>>,
    /// Google sign-in; `None` when `GOOGLE_CLIENT_ID` is not set.
    pub google: Option<Arc<dyn GoogleVerifier>>,
    /// Web Push; `None` when `VAPID_PRIVATE_KEY` is not set.
    pub push: Option<Push>,
    pub clock: Arc<dyn Fn() -> DateTime<Utc> + Send + Sync>,
}

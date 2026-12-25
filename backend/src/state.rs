use std::sync::Arc;

use chrono::{DateTime, Utc};
use sqlx::PgPool;

use crate::{
    ai::ReceiptReader, config::Config, crypto::Crypto, google::GoogleVerifier,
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
    pub clock: Arc<dyn Fn() -> DateTime<Utc> + Send + Sync>,
}

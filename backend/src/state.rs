use std::sync::Arc;

use chrono::{DateTime, Utc};
use sqlx::PgPool;

use crate::{config::Config, crypto::Crypto, telegram::client::BotApi};

#[derive(Clone)]
pub struct AppState {
    pub pool: PgPool,
    pub config: Arc<Config>,
    pub crypto: Arc<Crypto>,
    pub bot: Arc<dyn BotApi>,
    pub clock: Arc<dyn Fn() -> DateTime<Utc> + Send + Sync>,
}

use std::sync::Arc;

use chrono::{DateTime, Utc};
use sqlx::PgPool;

use crate::{config::Config, telegram::client::BotApi};

#[derive(Clone)]
pub struct AppState {
    pub pool: PgPool,
    pub config: Arc<Config>,
    pub bot: Arc<dyn BotApi>,
    pub clock: Arc<dyn Fn() -> DateTime<Utc> + Send + Sync>,
}

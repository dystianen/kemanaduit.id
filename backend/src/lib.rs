pub mod api;
pub mod config;
pub mod crypto;
pub mod domain;
pub mod error;
pub mod export;
pub mod parser;
pub mod state;
pub mod telegram;
pub mod util;

use axum::{routing::get, Router};

use crate::state::AppState;

pub fn build_app(state: AppState) -> Router {
    Router::new()
        .route("/healthz", get(healthz))
        .nest("/api", api::router(state.config.dev_login))
        .merge(telegram::webhook::router())
        .with_state(state)
}

async fn healthz() -> &'static str {
    "ok"
}

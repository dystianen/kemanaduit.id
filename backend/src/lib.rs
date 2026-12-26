pub mod ai;
pub mod api;
pub mod config;
pub mod crypto;
pub mod domain;
pub mod error;
pub mod export;
pub mod google;
pub mod i18n;
pub mod parser;
pub mod push;
pub mod state;
pub mod telegram;
pub mod util;

use axum::{middleware, routing::get, Router};

use crate::state::AppState;

pub fn build_app(state: AppState) -> Router {
    Router::new()
        .route("/healthz", get(healthz))
        .nest(
            "/api",
            api::router(state.config.dev_login).layer(middleware::from_fn_with_state(
                state.clone(),
                api::extract::localize_errors,
            )),
        )
        .merge(telegram::webhook::router())
        .with_state(state)
}

async fn healthz() -> &'static str {
    "ok"
}

use axum::{middleware, routing::get, routing::post, routing::put, Router};

use crate::state::AppState;

pub mod auth;
pub mod extract;
pub mod me;

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/config", get(auth::config))
        .route("/auth/telegram", post(auth::telegram))
        .route("/auth/magic", post(auth::magic))
        .route("/auth/dev-login", post(auth::dev_login))
        .route("/auth/logout", post(auth::logout))
        .route("/me", get(me::get_me).patch(me::patch_me))
        .route("/me/active-group", put(me::set_active_group))
        .layer(middleware::from_fn(extract::json_only))
}

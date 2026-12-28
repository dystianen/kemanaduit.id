use axum::{
    extract::DefaultBodyLimit, middleware, routing::delete, routing::get, routing::patch,
    routing::post, routing::put, Router,
};

use crate::state::AppState;

pub mod afford;
pub mod auth;
pub mod categories;
pub mod challenges;
pub mod debts;
pub mod extract;
pub mod goals;
pub mod groups;
pub mod imports;
pub mod me;
pub mod notifications;
pub mod progress;
pub mod quick;
pub mod receipts;
pub mod recurring;
pub mod reports;
pub mod splits;
pub mod transactions;
pub mod transfers;
pub mod wallets;

/// `/auth/dev-login` is only registered when `dev_login` is true, so a disabled
/// instance answers 404 for every request shape.
pub fn router(dev_login: bool) -> Router<AppState> {
    let router = Router::new()
        .route("/config", get(auth::config))
        .route("/auth/telegram", post(auth::telegram))
        .route("/auth/google", post(auth::google))
        .route("/auth/magic", post(auth::magic))
        .route("/auth/logout", post(auth::logout))
        .route("/me", get(me::get_me).patch(me::patch_me))
        .route("/me/active-group", put(me::set_active_group))
        .route("/me/onboarding", post(me::finish_onboarding))
        .route("/me/google", post(me::link_google))
        .route("/me/telegram-link", post(me::telegram_link))
        .route("/me/push", post(me::push_subscribe))
        // POST, not DELETE: the web client sends no body with DELETE.
        .route("/me/push/unsubscribe", post(me::push_unsubscribe))
        .route("/me/push/test", post(me::push_test))
        .route("/me/progress", get(progress::mine))
        .route("/groups", get(groups::list).post(groups::create))
        .route(
            "/groups/{gid}",
            patch(groups::rename).delete(groups::delete),
        )
        .route("/groups/{gid}/members", get(groups::members))
        .route("/groups/{gid}/progress", get(progress::group))
        .route(
            "/groups/{gid}/challenge",
            get(challenges::get).post(challenges::pick),
        )
        .route("/groups/{gid}/challenge/board", get(challenges::board))
        .route("/groups/{gid}/members/{uid}", delete(groups::remove_member))
        .route(
            "/groups/{gid}/invites",
            get(groups::list_invites).post(groups::create_invite),
        )
        .route(
            "/groups/{gid}/invites/{token}",
            delete(groups::revoke_invite),
        )
        .route("/invites/{token}", get(groups::preview_invite))
        .route("/invites/{token}/accept", post(groups::accept_invite))
        .route(
            "/groups/{gid}/wallets",
            get(wallets::list).post(wallets::create),
        )
        .route(
            "/groups/{gid}/wallets/{id}",
            patch(wallets::update).delete(wallets::delete),
        )
        .route(
            "/groups/{gid}/categories",
            get(categories::list).post(categories::create),
        )
        .route(
            "/groups/{gid}/categories/{id}",
            patch(categories::update).delete(categories::delete),
        )
        .route(
            "/groups/{gid}/categories/{id}/budget",
            put(categories::set_budget),
        )
        .route(
            "/groups/{gid}/categories/{id}/keywords",
            post(quick::add_keyword),
        )
        .route("/groups/{gid}/quick/parse", post(quick::parse))
        .route(
            "/groups/{gid}/transactions",
            get(transactions::list).post(transactions::create),
        )
        .route(
            "/groups/{gid}/transactions/export",
            get(transactions::export),
        )
        .route(
            "/groups/{gid}/transactions/{id}",
            get(transactions::get)
                .patch(transactions::update)
                .delete(transactions::delete),
        )
        .route(
            "/groups/{gid}/transactions/{id}/restore",
            post(transactions::restore),
        )
        .route("/groups/{gid}/reports/overview", get(reports::overview))
        .route("/groups/{gid}/reports/summary", get(reports::summary))
        .route("/groups/{gid}/reports/daily", get(reports::daily))
        .route("/groups/{gid}/reports/insights", get(reports::insights))
        .route("/groups/{gid}/reports/budgets", get(reports::budgets))
        .route("/groups/{gid}/reports/trend", get(reports::trend))
        .route("/groups/{gid}/afford", get(afford::check))
        .route("/groups/{gid}/notifications", get(notifications::list))
        .route("/notifications/read", post(notifications::mark_read))
        .route(
            "/groups/{gid}/transfers",
            get(transfers::list).post(transfers::create),
        )
        .route(
            "/groups/{gid}/transfers/{id}",
            patch(transfers::update).delete(transfers::delete),
        )
        .route("/groups/{gid}/goals", get(goals::list).post(goals::create))
        .route(
            "/groups/{gid}/goals/{id}",
            patch(goals::update).delete(goals::delete),
        )
        .route(
            "/groups/{gid}/goals/{id}/entries",
            get(goals::entries).post(goals::add_entry),
        )
        .route(
            "/groups/{gid}/goals/{id}/entries/{entry}",
            delete(goals::delete_entry),
        )
        .route("/groups/{gid}/debts", get(debts::list).post(debts::create))
        .route(
            "/groups/{gid}/debts/{id}",
            patch(debts::update).delete(debts::delete),
        )
        .route("/groups/{gid}/debts/{id}/payments", post(debts::pay))
        .route("/groups/{gid}/splits", post(splits::create))
        .route(
            "/groups/{gid}/import",
            post(imports::commit).layer(DefaultBodyLimit::max(4 * 1024 * 1024)),
        )
        .route(
            "/groups/{gid}/import/prepare",
            post(imports::prepare).layer(DefaultBodyLimit::max(4 * 1024 * 1024)),
        )
        .route(
            "/groups/{gid}/import/scan",
            // Base64 of a file up to 10 MB.
            post(imports::scan).layer(DefaultBodyLimit::max(15 * 1024 * 1024)),
        )
        .route(
            "/groups/{gid}/recurring",
            get(recurring::list).post(recurring::create),
        )
        .route(
            "/groups/{gid}/recurring/{id}",
            patch(recurring::update).delete(recurring::delete),
        )
        .route(
            "/groups/{gid}/recurring/{id}/record",
            post(recurring::record),
        )
        .route("/groups/{gid}/recurring/{id}/skip", post(recurring::skip))
        .route(
            "/groups/{gid}/receipts/scan",
            // Base64 of an image up to 8 MB.
            post(receipts::scan).layer(DefaultBodyLimit::max(12 * 1024 * 1024)),
        )
        .route(
            "/groups/{gid}/debts/{id}/payments/{payment}",
            delete(debts::delete_payment),
        );
    let router = if dev_login {
        router.route("/auth/dev-login", post(auth::dev_login))
    } else {
        router
    };
    // route_layer: unmatched paths stay a plain 404 instead of hitting the 415 check.
    router.route_layer(middleware::from_fn(extract::json_only))
}

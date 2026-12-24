mod common;

use axum::http::{Method, StatusCode};
use common::TestApp;
use sqlx::PgPool;

#[sqlx::test(migrations = "./migrations")]
async fn health_ok(pool: PgPool) {
    let app = TestApp::new(pool).await;
    let (status, _) = app.request(Method::GET, "/healthz", None, None).await;
    assert_eq!(status, StatusCode::OK);
}

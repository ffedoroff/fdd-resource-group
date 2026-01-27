pub mod api;
pub mod error;

use axum::{
    http::StatusCode,
    response::IntoResponse,
    routing::get,
    Router,
};
use sqlx::SqlitePool;

#[derive(Clone)]
pub struct AppState {
    pub db: SqlitePool,
}

/// Create the application router (used by main.rs and tests)
pub fn create_app(db: SqlitePool) -> Router {
    let app_state = AppState { db };

    // Public routes (no authentication required)
    let public_routes = Router::new()
        .route("/health", get(health_check))
        .route("/openapi.yaml", get(api::openapi::get_openapi_spec));

    Router::new()
        .merge(public_routes)
        .with_state(app_state)
}

async fn health_check() -> impl IntoResponse {
    (StatusCode::OK, "OK")
}

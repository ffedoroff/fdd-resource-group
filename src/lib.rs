pub mod api;
pub mod domain;
pub mod error;
pub mod groups;
pub mod references;
pub mod types;
pub mod utils;

use axum::{
    http::StatusCode,
    middleware,
    response::IntoResponse,
    routing::{delete, get, patch, post},
    Router,
};
use sqlx::SqlitePool;

#[derive(Clone)]
pub struct AppState {
    pub db: SqlitePool,
}

// @fdd-req:fdd-resource-group-feature-rest-api-foundation-req-http-server:ph-1
// @fdd-flow:fdd-resource-group-feature-rest-api-foundation-flow-authenticated-request:ph-1
// fdd-begin fdd-resource-group-feature-rest-api-foundation-req-http-server:ph-1:inst-route-registration
// fdd-begin fdd-resource-group-feature-rest-api-foundation-flow-authenticated-request:ph-1:inst-route-request
/// Create the application router (used by main.rs and tests)
pub fn create_app(db: SqlitePool) -> Router {
    let app_state = AppState { db };

    // Public routes (no authentication required)
    let public_routes = Router::new()
        .route("/health", get(health_check))
        .route("/openapi.yaml", get(api::openapi::get_openapi_spec));

    // Protected routes (authentication required)
    let protected_routes = Router::new()
        .route("/types", post(api::types::create_type))
        .route("/types", get(api::types::list_types))
        .route("/types/:code", get(api::types::get_type))
        .route("/types/:code", patch(api::types::update_type))
        .route("/types/:code", delete(api::types::delete_type))
        .route("/groups", post(api::groups::create_group))
        .route("/groups/:id", get(api::groups::get_group))
        .route("/groups/:id", patch(api::groups::update_group))
        .route("/groups/:id", delete(api::groups::delete_group))
        .route("/groups/:id/move", post(api::groups::move_group))
        .route("/groups/:id/ancestors", get(api::groups::query_ancestors))
        .route("/groups/:id/descendants", get(api::groups::query_descendants))
        .route("/groups/:id/references", post(api::references::create_reference))
        .route("/groups/:id/references", get(api::references::list_references))
        .route("/groups/:id/references/:reference_id", delete(api::references::delete_reference))
        .route_layer(middleware::from_fn_with_state(
            app_state.db.clone(),
            api::middleware::auth_middleware,
        ))
        .with_state(app_state.db.clone());

    Router::new()
        .merge(public_routes)
        .merge(protected_routes)
        .with_state(app_state)
}
// fdd-end fdd-resource-group-feature-rest-api-foundation-flow-authenticated-request:ph-1:inst-route-request
// fdd-end fdd-resource-group-feature-rest-api-foundation-req-http-server:ph-1:inst-route-registration

async fn health_check() -> impl IntoResponse {
    (StatusCode::OK, "OK")
}

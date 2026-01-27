// @fdd-flow:fdd-resource-group-feature-rest-api-foundation-flow-authenticated-request:ph-1
// fdd-begin fdd-resource-group-feature-rest-api-foundation-flow-authenticated-request:ph-1:inst-route-request
use axum::Router;
use sqlx::SqlitePool;

/// Helper module for route definitions
/// 
/// To create protected routes with authentication, use this pattern in main.rs:
/// ```rust,ignore
/// use axum::{Router, routing::post, middleware};
/// use resource_group::api::middleware::auth_middleware;
/// 
/// async fn create_type() {}
/// 
/// // In your main function:
/// let protected = Router::new()
///     .route("/types", post(create_type))
///     .route_layer(middleware::from_fn_with_state(
///         app_state.db.clone(),
///         auth_middleware,
///     ));
/// ```
/// 
/// This applies authentication middleware to all routes in the router.
/// The middleware validates Bearer tokens and attaches application_id to request extensions.
pub fn create_protected_router() -> Router<SqlitePool> {
    Router::new()
        // Protected routes will be added here as features are implemented
}
// fdd-end fdd-resource-group-feature-rest-api-foundation-flow-authenticated-request:ph-1:inst-route-request

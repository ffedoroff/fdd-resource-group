// fdd-begin fdd-resource-group-feature-rest-api-foundation-req-authentication:ph-2:inst-validate-token
// Tests for authentication middleware
use axum::{
    body::Body,
    http::{Request, StatusCode},
    middleware,
    response::IntoResponse,
    routing::get,
    Router,
};
use http_body_util::BodyExt;
use tower::ServiceExt;
use sqlx::SqlitePool;
use chrono::Utc;
use resource_group::api::middleware::auth_middleware;
use sha2::{Digest, Sha256};

async fn setup_test_db() -> SqlitePool {
    let pool = SqlitePool::connect("sqlite::memory:").await.unwrap();
    sqlx::migrate!("./migrations").run(&pool).await.unwrap();
    pool
}

async fn create_test_token(pool: &SqlitePool, token_hash: &str, application_id: &str) {
    let expires_at = Utc::now() + chrono::Duration::days(1);
    let created_at = Utc::now();
    sqlx::query(
        "INSERT INTO access_tokens (token_hash, application_id, expires_at, created_at) VALUES (?, ?, ?, ?)"
    )
    .bind(token_hash)
    .bind(application_id)
    .bind(expires_at)
    .bind(created_at)
    .execute(pool)
    .await
    .unwrap();
}

async fn test_handler() -> impl IntoResponse {
    (StatusCode::OK, "OK")
}

#[tokio::test]
async fn test_auth_middleware_missing_header() {
    let db = setup_test_db().await;

    let app = Router::new()
        .route("/test", get(test_handler))
        .route_layer(middleware::from_fn_with_state(db.clone(), auth_middleware))
        .with_state(db);

    let req = Request::builder()
        .method("GET")
        .uri("/test")
        .body(Body::empty())
        .unwrap();

    let resp = app.oneshot(req).await.unwrap();
    assert_eq!(resp.status(), StatusCode::UNAUTHORIZED);
}

#[tokio::test]
async fn test_auth_middleware_invalid_format() {
    let db = setup_test_db().await;

    let app = Router::new()
        .route("/test", get(test_handler))
        .route_layer(middleware::from_fn_with_state(db.clone(), auth_middleware))
        .with_state(db);

    let req = Request::builder()
        .method("GET")
        .uri("/test")
        .header("Authorization", "InvalidFormat token123")
        .body(Body::empty())
        .unwrap();

    let resp = app.oneshot(req).await.unwrap();
    assert_eq!(resp.status(), StatusCode::UNAUTHORIZED);
}

#[tokio::test]
async fn test_auth_middleware_empty_token() {
    let db = setup_test_db().await;

    let app = Router::new()
        .route("/test", get(test_handler))
        .route_layer(middleware::from_fn_with_state(db.clone(), auth_middleware))
        .with_state(db);

    let req = Request::builder()
        .method("GET")
        .uri("/test")
        .header("Authorization", "Bearer ")
        .body(Body::empty())
        .unwrap();

    let resp = app.oneshot(req).await.unwrap();
    assert_eq!(resp.status(), StatusCode::UNAUTHORIZED);
}

#[tokio::test]
async fn test_auth_middleware_token_not_found() {
    let db = setup_test_db().await;

    let app = Router::new()
        .route("/test", get(test_handler))
        .route_layer(middleware::from_fn_with_state(db.clone(), auth_middleware))
        .with_state(db);

    let req = Request::builder()
        .method("GET")
        .uri("/test")
        .header("Authorization", "Bearer nonexistent-token")
        .body(Body::empty())
        .unwrap();

    let resp = app.oneshot(req).await.unwrap();
    assert_eq!(resp.status(), StatusCode::UNAUTHORIZED);
}

#[tokio::test]
async fn test_auth_middleware_valid_token() {
    let db = setup_test_db().await;

    // Create a test token
    let token = "test-token-123";
    let mut hasher = Sha256::new();
    hasher.update(token.as_bytes());
    let token_hash = format!("{:x}", hasher.finalize());

    create_test_token(&db, &token_hash, "app-123").await;

    let app = Router::new()
        .route("/test", get(test_handler))
        .route_layer(middleware::from_fn_with_state(db.clone(), auth_middleware))
        .with_state(db);

    let req = Request::builder()
        .method("GET")
        .uri("/test")
        .header("Authorization", format!("Bearer {}", token))
        .body(Body::empty())
        .unwrap();

    let resp = app.oneshot(req).await.unwrap();
    assert_eq!(resp.status(), StatusCode::OK);
}

#[tokio::test]
async fn test_auth_middleware_expired_token() {
    let db = setup_test_db().await;

    let token = "expired-token";
    let mut hasher = Sha256::new();
    hasher.update(token.as_bytes());
    let token_hash = format!("{:x}", hasher.finalize());

    // Create expired token (created_at must be before expires_at due to CHECK constraint)
    let created_at = Utc::now() - chrono::Duration::days(2);
    let expires_at = Utc::now() - chrono::Duration::days(1);
    sqlx::query(
        "INSERT INTO access_tokens (token_hash, application_id, expires_at, created_at) VALUES (?, ?, ?, ?)"
    )
    .bind(&token_hash)
    .bind("app-123")
    .bind(expires_at)
    .bind(created_at)
    .execute(&db)
    .await
    .unwrap();

    let app = Router::new()
        .route("/test", get(test_handler))
        .route_layer(middleware::from_fn_with_state(db.clone(), auth_middleware))
        .with_state(db);

    let req = Request::builder()
        .method("GET")
        .uri("/test")
        .header("Authorization", format!("Bearer {}", token))
        .body(Body::empty())
        .unwrap();

    let resp = app.oneshot(req).await.unwrap();
    assert_eq!(resp.status(), StatusCode::UNAUTHORIZED);
}

#[tokio::test]
async fn test_auth_middleware_revoked_token() {
    let db = setup_test_db().await;

    let token = "revoked-token";
    let mut hasher = Sha256::new();
    hasher.update(token.as_bytes());
    let token_hash = format!("{:x}", hasher.finalize());

    // Create revoked token
    let expires_at = Utc::now() + chrono::Duration::days(1);
    let revoked_at = Utc::now();
    let created_at = Utc::now();
    sqlx::query(
        "INSERT INTO access_tokens (token_hash, application_id, expires_at, revoked_at, created_at) VALUES (?, ?, ?, ?, ?)"
    )
    .bind(&token_hash)
    .bind("app-123")
    .bind(expires_at)
    .bind(revoked_at)
    .bind(created_at)
    .execute(&db)
    .await
    .unwrap();

    let app = Router::new()
        .route("/test", get(test_handler))
        .route_layer(middleware::from_fn_with_state(db.clone(), auth_middleware))
        .with_state(db);

    let req = Request::builder()
        .method("GET")
        .uri("/test")
        .header("Authorization", format!("Bearer {}", token))
        .body(Body::empty())
        .unwrap();

    let resp = app.oneshot(req).await.unwrap();
    assert_eq!(resp.status(), StatusCode::UNAUTHORIZED);
}
// fdd-end fdd-resource-group-feature-rest-api-foundation-req-authentication:ph-2:inst-validate-token

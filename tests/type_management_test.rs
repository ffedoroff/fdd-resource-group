// Integration tests for type management operations
use axum::{body::Body, http::{Request, StatusCode, header::{AUTHORIZATION, CONTENT_TYPE}}};
use tower::ServiceExt;
use sqlx::SqlitePool;
use sha2::{Digest, Sha256};
use chrono::Utc;

// Helper to create test app and return both app and db
async fn create_test_app() -> (axum::Router, SqlitePool) {
    let db = SqlitePool::connect("sqlite::memory:")
        .await
        .unwrap();

    sqlx::migrate!("./migrations")
        .run(&db)
        .await
        .unwrap();

    (resource_group::create_app(db.clone()), db)
}

// Helper to create a test token
async fn create_test_token(pool: &SqlitePool, token: &str, application_id: &str) {
    let mut hasher = Sha256::new();
    hasher.update(token.as_bytes());
    let token_hash = format!("{:x}", hasher.finalize());
    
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

#[tokio::test]
async fn test_create_type_success() {
    let (app, db) = create_test_app().await;
    
    create_test_token(&db, "test-token", "app-123").await;

    let body = serde_json::json!({
        "code": "organization",
        "allowed_parent_types": []
    });

    let req = Request::builder()
        .method("POST")
        .uri("/types")
        .header(AUTHORIZATION, "Bearer test-token")
        .header(CONTENT_TYPE, "application/json")
        .body(Body::from(serde_json::to_string(&body).unwrap()))
        .unwrap();

    let resp = app.oneshot(req).await.unwrap();
    assert_eq!(resp.status(), StatusCode::CREATED);
    
    let headers = resp.headers();
    assert!(headers.get("location").is_some());
    
    let body_bytes = axum::body::to_bytes(resp.into_body(), usize::MAX).await.unwrap();
    let response: serde_json::Value = serde_json::from_slice(&body_bytes).unwrap();
    assert_eq!(response["code"], "organization");
    assert_eq!(response["owner_id"], "app-123");
}

#[tokio::test]
async fn test_create_type_with_parent_types() {
    let (app, db) = create_test_app().await;
    
    create_test_token(&db, "test-token", "app-123").await;
    
    // Create parent type first
    let parent_body = serde_json::json!({
        "code": "organization",
        "allowed_parent_types": []
    });
    let parent_req = Request::builder()
        .method("POST")
        .uri("/types")
        .header(AUTHORIZATION, "Bearer test-token")
        .header(CONTENT_TYPE, "application/json")
        .body(Body::from(serde_json::to_string(&parent_body).unwrap()))
        .unwrap();
    app.clone().oneshot(parent_req).await.unwrap();

    let body = serde_json::json!({
        "code": "department",
        "allowed_parent_types": ["organization"]
    });

    let req = Request::builder()
        .method("POST")
        .uri("/types")
        .header(AUTHORIZATION, "Bearer test-token")
        .header(CONTENT_TYPE, "application/json")
        .body(Body::from(serde_json::to_string(&body).unwrap()))
        .unwrap();

    let resp = app.oneshot(req).await.unwrap();
    assert_eq!(resp.status(), StatusCode::CREATED);
}

#[tokio::test]
async fn test_create_type_duplicate() {
    let (app, db) = create_test_app().await;
    
    create_test_token(&db, "test-token", "app-123").await;

    let body = serde_json::json!({
        "code": "organization",
        "allowed_parent_types": []
    });

    // Create first type
    let req1 = Request::builder()
        .method("POST")
        .uri("/types")
        .header(AUTHORIZATION, "Bearer test-token")
        .header(CONTENT_TYPE, "application/json")
        .body(Body::from(serde_json::to_string(&body).unwrap()))
        .unwrap();
    app.clone().oneshot(req1).await.unwrap();

    // Try to create duplicate
    let req2 = Request::builder()
        .method("POST")
        .uri("/types")
        .header(AUTHORIZATION, "Bearer test-token")
        .header(CONTENT_TYPE, "application/json")
        .body(Body::from(serde_json::to_string(&body).unwrap()))
        .unwrap();

    let resp = app.oneshot(req2).await.unwrap();
    assert_eq!(resp.status(), StatusCode::CONFLICT);
}

#[tokio::test]
async fn test_create_type_invalid_code_empty() {
    let (app, db) = create_test_app().await;
    
    create_test_token(&db, "test-token", "app-123").await;

    let body = serde_json::json!({
        "code": "",
        "allowed_parent_types": []
    });

    let req = Request::builder()
        .method("POST")
        .uri("/types")
        .header(AUTHORIZATION, "Bearer test-token")
        .header(CONTENT_TYPE, "application/json")
        .body(Body::from(serde_json::to_string(&body).unwrap()))
        .unwrap();

    let resp = app.oneshot(req).await.unwrap();
    assert_eq!(resp.status(), StatusCode::BAD_REQUEST);
}

#[tokio::test]
async fn test_create_type_invalid_code_too_long() {
    let (app, db) = create_test_app().await;
    
    create_test_token(&db, "test-token", "app-123").await;

    let body = serde_json::json!({
        "code": "a".repeat(64),
        "allowed_parent_types": []
    });

    let req = Request::builder()
        .method("POST")
        .uri("/types")
        .header(AUTHORIZATION, "Bearer test-token")
        .header(CONTENT_TYPE, "application/json")
        .body(Body::from(serde_json::to_string(&body).unwrap()))
        .unwrap();

    let resp = app.oneshot(req).await.unwrap();
    assert_eq!(resp.status(), StatusCode::BAD_REQUEST);
}

#[tokio::test]
async fn test_create_type_invalid_code_with_spaces() {
    let (app, db) = create_test_app().await;
    
    create_test_token(&db, "test-token", "app-123").await;

    let body = serde_json::json!({
        "code": "invalid code",
        "allowed_parent_types": []
    });

    let req = Request::builder()
        .method("POST")
        .uri("/types")
        .header(AUTHORIZATION, "Bearer test-token")
        .header(CONTENT_TYPE, "application/json")
        .body(Body::from(serde_json::to_string(&body).unwrap()))
        .unwrap();

    let resp = app.oneshot(req).await.unwrap();
    assert_eq!(resp.status(), StatusCode::BAD_REQUEST);
}

#[tokio::test]
async fn test_create_type_invalid_parent_type() {
    let (app, db) = create_test_app().await;
    
    create_test_token(&db, "test-token", "app-123").await;

    let body = serde_json::json!({
        "code": "department",
        "allowed_parent_types": ["nonexistent"]
    });

    let req = Request::builder()
        .method("POST")
        .uri("/types")
        .header(AUTHORIZATION, "Bearer test-token")
        .header(CONTENT_TYPE, "application/json")
        .body(Body::from(serde_json::to_string(&body).unwrap()))
        .unwrap();

    let resp = app.oneshot(req).await.unwrap();
    assert_eq!(resp.status(), StatusCode::BAD_REQUEST);
}

#[tokio::test]
async fn test_get_type_success() {
    let (app, db) = create_test_app().await;
    
    create_test_token(&db, "test-token", "app-123").await;

    // Create type first
    let create_body = serde_json::json!({
        "code": "organization",
        "allowed_parent_types": []
    });
    let create_req = Request::builder()
        .method("POST")
        .uri("/types")
        .header(AUTHORIZATION, "Bearer test-token")
        .header(CONTENT_TYPE, "application/json")
        .body(Body::from(serde_json::to_string(&create_body).unwrap()))
        .unwrap();
    app.clone().oneshot(create_req).await.unwrap();

    // Get type
    let req = Request::builder()
        .method("GET")
        .uri("/types/organization")
        .header(AUTHORIZATION, "Bearer test-token")
        .body(Body::empty())
        .unwrap();

    let resp = app.oneshot(req).await.unwrap();
    assert_eq!(resp.status(), StatusCode::OK);
    
    let body_bytes = axum::body::to_bytes(resp.into_body(), usize::MAX).await.unwrap();
    let response: serde_json::Value = serde_json::from_slice(&body_bytes).unwrap();
    assert_eq!(response["code"], "organization");
}

#[tokio::test]
async fn test_get_type_not_found() {
    let (app, db) = create_test_app().await;
    
    create_test_token(&db, "test-token", "app-123").await;

    let req = Request::builder()
        .method("GET")
        .uri("/types/nonexistent")
        .header(AUTHORIZATION, "Bearer test-token")
        .body(Body::empty())
        .unwrap();

    let resp = app.oneshot(req).await.unwrap();
    assert_eq!(resp.status(), StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn test_list_types_success() {
    let (app, db) = create_test_app().await;
    
    create_test_token(&db, "test-token", "app-123").await;

    // Create multiple types
    for code in ["type-a", "type-b", "type-c"] {
        let body = serde_json::json!({
            "code": code,
            "allowed_parent_types": []
        });
        let req = Request::builder()
            .method("POST")
            .uri("/types")
            .header(AUTHORIZATION, "Bearer test-token")
            .header(CONTENT_TYPE, "application/json")
            .body(Body::from(serde_json::to_string(&body).unwrap()))
            .unwrap();
        app.clone().oneshot(req).await.unwrap();
    }

    let req = Request::builder()
        .method("GET")
        .uri("/types")
        .header(AUTHORIZATION, "Bearer test-token")
        .body(Body::empty())
        .unwrap();

    let resp = app.oneshot(req).await.unwrap();
    assert_eq!(resp.status(), StatusCode::OK);
    
    let body_bytes = axum::body::to_bytes(resp.into_body(), usize::MAX).await.unwrap();
    let response: Vec<serde_json::Value> = serde_json::from_slice(&body_bytes).unwrap();
    assert_eq!(response.len(), 3);
}

#[tokio::test]
async fn test_update_type_success() {
    let (app, db) = create_test_app().await;
    
    create_test_token(&db, "test-token", "app-123").await;

    // Create type first
    let create_body = serde_json::json!({
        "code": "organization",
        "allowed_parent_types": []
    });
    let create_req = Request::builder()
        .method("POST")
        .uri("/types")
        .header(AUTHORIZATION, "Bearer test-token")
        .header(CONTENT_TYPE, "application/json")
        .body(Body::from(serde_json::to_string(&create_body).unwrap()))
        .unwrap();
    app.clone().oneshot(create_req).await.unwrap();

    // Create parent type
    let parent_body = serde_json::json!({
        "code": "company",
        "allowed_parent_types": []
    });
    let parent_req = Request::builder()
        .method("POST")
        .uri("/types")
        .header(AUTHORIZATION, "Bearer test-token")
        .header(CONTENT_TYPE, "application/json")
        .body(Body::from(serde_json::to_string(&parent_body).unwrap()))
        .unwrap();
    app.clone().oneshot(parent_req).await.unwrap();

    // Update type
    let update_body = serde_json::json!({
        "allowed_parent_types": ["company"]
    });
    let req = Request::builder()
        .method("PATCH")
        .uri("/types/organization")
        .header(AUTHORIZATION, "Bearer test-token")
        .header(CONTENT_TYPE, "application/json")
        .body(Body::from(serde_json::to_string(&update_body).unwrap()))
        .unwrap();

    let resp = app.oneshot(req).await.unwrap();
    assert_eq!(resp.status(), StatusCode::OK);
    
    let body_bytes = axum::body::to_bytes(resp.into_body(), usize::MAX).await.unwrap();
    let response: serde_json::Value = serde_json::from_slice(&body_bytes).unwrap();
    assert_eq!(response["code"], "organization");
    let parents: Vec<String> = serde_json::from_value(response["allowed_parent_types"].clone()).unwrap();
    assert_eq!(parents, vec!["company"]);
}

#[tokio::test]
async fn test_update_type_not_owner() {
    let (app, db) = create_test_app().await;
    
    create_test_token(&db, "test-token", "app-123").await;
    create_test_token(&db, "other-token", "app-456").await;

    // Create type with app-123
    let create_body = serde_json::json!({
        "code": "organization",
        "allowed_parent_types": []
    });
    let create_req = Request::builder()
        .method("POST")
        .uri("/types")
        .header(AUTHORIZATION, "Bearer test-token")
        .header(CONTENT_TYPE, "application/json")
        .body(Body::from(serde_json::to_string(&create_body).unwrap()))
        .unwrap();
    app.clone().oneshot(create_req).await.unwrap();

    // Try to update with different app
    let update_body = serde_json::json!({
        "allowed_parent_types": []
    });
    let req = Request::builder()
        .method("PATCH")
        .uri("/types/organization")
        .header(AUTHORIZATION, "Bearer other-token")
        .header(CONTENT_TYPE, "application/json")
        .body(Body::from(serde_json::to_string(&update_body).unwrap()))
        .unwrap();

    let resp = app.oneshot(req).await.unwrap();
    assert_eq!(resp.status(), StatusCode::FORBIDDEN);
}

#[tokio::test]
async fn test_update_type_not_found() {
    let (app, db) = create_test_app().await;
    
    create_test_token(&db, "test-token", "app-123").await;

    let update_body = serde_json::json!({
        "allowed_parent_types": []
    });
    let req = Request::builder()
        .method("PATCH")
        .uri("/types/nonexistent")
        .header(AUTHORIZATION, "Bearer test-token")
        .header(CONTENT_TYPE, "application/json")
        .body(Body::from(serde_json::to_string(&update_body).unwrap()))
        .unwrap();

    let resp = app.oneshot(req).await.unwrap();
    assert_eq!(resp.status(), StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn test_delete_type_success() {
    let (app, db) = create_test_app().await;
    
    create_test_token(&db, "test-token", "app-123").await;

    // Create type first
    let create_body = serde_json::json!({
        "code": "organization",
        "allowed_parent_types": []
    });
    let create_req = Request::builder()
        .method("POST")
        .uri("/types")
        .header(AUTHORIZATION, "Bearer test-token")
        .header(CONTENT_TYPE, "application/json")
        .body(Body::from(serde_json::to_string(&create_body).unwrap()))
        .unwrap();
    app.clone().oneshot(create_req).await.unwrap();

    // Delete type
    let req = Request::builder()
        .method("DELETE")
        .uri("/types/organization")
        .header(AUTHORIZATION, "Bearer test-token")
        .body(Body::empty())
        .unwrap();

    let resp = app.oneshot(req).await.unwrap();
    assert_eq!(resp.status(), StatusCode::NO_CONTENT);
}

#[tokio::test]
async fn test_delete_type_not_owner() {
    let (app, db) = create_test_app().await;
    
    create_test_token(&db, "test-token", "app-123").await;
    create_test_token(&db, "other-token", "app-456").await;

    // Create type with app-123
    let create_body = serde_json::json!({
        "code": "organization",
        "allowed_parent_types": []
    });
    let create_req = Request::builder()
        .method("POST")
        .uri("/types")
        .header(AUTHORIZATION, "Bearer test-token")
        .header(CONTENT_TYPE, "application/json")
        .body(Body::from(serde_json::to_string(&create_body).unwrap()))
        .unwrap();
    app.clone().oneshot(create_req).await.unwrap();

    // Try to delete with different app
    let req = Request::builder()
        .method("DELETE")
        .uri("/types/organization")
        .header(AUTHORIZATION, "Bearer other-token")
        .body(Body::empty())
        .unwrap();

    let resp = app.oneshot(req).await.unwrap();
    assert_eq!(resp.status(), StatusCode::FORBIDDEN);
}

#[tokio::test]
async fn test_delete_type_in_use() {
    let (app, db) = create_test_app().await;
    
    create_test_token(&db, "test-token", "app-123").await;

    // Create type
    let create_body = serde_json::json!({
        "code": "organization",
        "allowed_parent_types": []
    });
    let create_req = Request::builder()
        .method("POST")
        .uri("/types")
        .header(AUTHORIZATION, "Bearer test-token")
        .header(CONTENT_TYPE, "application/json")
        .body(Body::from(serde_json::to_string(&create_body).unwrap()))
        .unwrap();
    app.clone().oneshot(create_req).await.unwrap();

    // Create group with this type
    let group_body = serde_json::json!({
        "type_code": "organization",
        "name": "Test Group"
    });
    let group_req = Request::builder()
        .method("POST")
        .uri("/groups")
        .header(AUTHORIZATION, "Bearer test-token")
        .header(CONTENT_TYPE, "application/json")
        .body(Body::from(serde_json::to_string(&group_body).unwrap()))
        .unwrap();
    app.clone().oneshot(group_req).await.unwrap();

    // Try to delete type (should fail because it's in use)
    let req = Request::builder()
        .method("DELETE")
        .uri("/types/organization")
        .header(AUTHORIZATION, "Bearer test-token")
        .body(Body::empty())
        .unwrap();

    let resp = app.oneshot(req).await.unwrap();
    assert_eq!(resp.status(), StatusCode::CONFLICT);
}

#[tokio::test]
async fn test_delete_type_not_found() {
    let (app, db) = create_test_app().await;
    
    create_test_token(&db, "test-token", "app-123").await;

    let req = Request::builder()
        .method("DELETE")
        .uri("/types/nonexistent")
        .header(AUTHORIZATION, "Bearer test-token")
        .body(Body::empty())
        .unwrap();

    let resp = app.oneshot(req).await.unwrap();
    assert_eq!(resp.status(), StatusCode::NOT_FOUND);
}

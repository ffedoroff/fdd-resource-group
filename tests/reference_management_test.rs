// Integration tests for reference management operations
use axum::{body::Body, http::{Request, StatusCode, header::{AUTHORIZATION, CONTENT_TYPE}}};
use tower::ServiceExt;
use sqlx::SqlitePool;
use sha2::{Digest, Sha256};
use chrono::Utc;
use uuid::Uuid;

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

// Helper to create a test type
async fn create_test_type(pool: &SqlitePool, code: &str) {
    let allowed_parents_json = serde_json::to_string::<Vec<&str>>(&vec![]).unwrap();
    sqlx::query(
        "INSERT INTO resource_group_types (code, allowed_parent_types, owner_id, owner_type, created_at, updated_at) VALUES (?, ?, 'app-123', 'application', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP)"
    )
    .bind(code)
    .bind(allowed_parents_json)
    .execute(pool)
    .await
    .unwrap();
}

// Helper to create a test group
async fn create_test_group(pool: &SqlitePool, type_code: &str, name: &str) -> String {
    let group_id = Uuid::new_v4().to_string();
    sqlx::query(
        "INSERT INTO resource_groups (id, type_code, name, created_at, updated_at) VALUES (?, ?, ?, CURRENT_TIMESTAMP, CURRENT_TIMESTAMP)"
    )
    .bind(&group_id)
    .bind(type_code)
    .bind(name)
    .execute(pool)
    .await
    .unwrap();
    
    // Insert into closure table (self-reference)
    sqlx::query(
        "INSERT INTO closure_table (ancestor_id, descendant_id, depth) VALUES (?, ?, 0)"
    )
    .bind(&group_id)
    .bind(&group_id)
    .execute(pool)
    .await
    .unwrap();
    
    group_id
}

#[tokio::test]
async fn test_create_reference_success() {
    let (app, db) = create_test_app().await;
    
    create_test_token(&db, "test-token", "app-123").await;
    create_test_type(&db, "organization").await;
    let group_id = create_test_group(&db, "organization", "Test Group").await;

    let body = serde_json::json!({
        "external_resource_id": "ext-123",
        "external_resource_type": "user"
    });

    let req = Request::builder()
        .method("POST")
        .uri(&format!("/groups/{}/references", group_id))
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
    assert_eq!(response["group_id"], group_id);
    assert_eq!(response["external_resource_id"], "ext-123");
    assert_eq!(response["external_resource_type"], "user");
}

#[tokio::test]
async fn test_create_reference_group_not_found() {
    let (app, db) = create_test_app().await;
    
    create_test_token(&db, "test-token", "app-123").await;

    let body = serde_json::json!({
        "external_resource_id": "ext-123",
        "external_resource_type": "user"
    });

    let req = Request::builder()
        .method("POST")
        .uri("/groups/nonexistent-id/references")
        .header(AUTHORIZATION, "Bearer test-token")
        .header(CONTENT_TYPE, "application/json")
        .body(Body::from(serde_json::to_string(&body).unwrap()))
        .unwrap();

    let resp = app.oneshot(req).await.unwrap();
    assert_eq!(resp.status(), StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn test_create_reference_empty_resource_id() {
    let (app, db) = create_test_app().await;
    
    create_test_token(&db, "test-token", "app-123").await;
    create_test_type(&db, "organization").await;
    let group_id = create_test_group(&db, "organization", "Test Group").await;

    let body = serde_json::json!({
        "external_resource_id": "",
        "external_resource_type": "user"
    });

    let req = Request::builder()
        .method("POST")
        .uri(&format!("/groups/{}/references", group_id))
        .header(AUTHORIZATION, "Bearer test-token")
        .header(CONTENT_TYPE, "application/json")
        .body(Body::from(serde_json::to_string(&body).unwrap()))
        .unwrap();

    let resp = app.oneshot(req).await.unwrap();
    assert_eq!(resp.status(), StatusCode::BAD_REQUEST);
}

#[tokio::test]
async fn test_create_reference_empty_resource_type() {
    let (app, db) = create_test_app().await;
    
    create_test_token(&db, "test-token", "app-123").await;
    create_test_type(&db, "organization").await;
    let group_id = create_test_group(&db, "organization", "Test Group").await;

    let body = serde_json::json!({
        "external_resource_id": "ext-123",
        "external_resource_type": ""
    });

    let req = Request::builder()
        .method("POST")
        .uri(&format!("/groups/{}/references", group_id))
        .header(AUTHORIZATION, "Bearer test-token")
        .header(CONTENT_TYPE, "application/json")
        .body(Body::from(serde_json::to_string(&body).unwrap()))
        .unwrap();

    let resp = app.oneshot(req).await.unwrap();
    assert_eq!(resp.status(), StatusCode::BAD_REQUEST);
}

#[tokio::test]
async fn test_create_reference_duplicate() {
    let (app, db) = create_test_app().await;
    
    create_test_token(&db, "test-token", "app-123").await;
    create_test_type(&db, "organization").await;
    let group_id = create_test_group(&db, "organization", "Test Group").await;

    let body = serde_json::json!({
        "external_resource_id": "ext-123",
        "external_resource_type": "user"
    });

    // Create first reference
    let req1 = Request::builder()
        .method("POST")
        .uri(&format!("/groups/{}/references", group_id))
        .header(AUTHORIZATION, "Bearer test-token")
        .header(CONTENT_TYPE, "application/json")
        .body(Body::from(serde_json::to_string(&body).unwrap()))
        .unwrap();
    app.clone().oneshot(req1).await.unwrap();

    // Try to create duplicate
    let req2 = Request::builder()
        .method("POST")
        .uri(&format!("/groups/{}/references", group_id))
        .header(AUTHORIZATION, "Bearer test-token")
        .header(CONTENT_TYPE, "application/json")
        .body(Body::from(serde_json::to_string(&body).unwrap()))
        .unwrap();

    let resp = app.oneshot(req2).await.unwrap();
    assert_eq!(resp.status(), StatusCode::CONFLICT);
}

#[tokio::test]
async fn test_list_references_success() {
    let (app, db) = create_test_app().await;
    
    create_test_token(&db, "test-token", "app-123").await;
    create_test_type(&db, "organization").await;
    let group_id = create_test_group(&db, "organization", "Test Group").await;

    // Create multiple references
    for i in 1..=3 {
        let body = serde_json::json!({
            "external_resource_id": format!("ext-{}", i),
            "external_resource_type": "user"
        });
        let req = Request::builder()
            .method("POST")
            .uri(&format!("/groups/{}/references", group_id))
            .header(AUTHORIZATION, "Bearer test-token")
            .header(CONTENT_TYPE, "application/json")
            .body(Body::from(serde_json::to_string(&body).unwrap()))
            .unwrap();
        app.clone().oneshot(req).await.unwrap();
    }

    let req = Request::builder()
        .method("GET")
        .uri(&format!("/groups/{}/references", group_id))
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
async fn test_list_references_group_not_found() {
    let (app, db) = create_test_app().await;
    
    create_test_token(&db, "test-token", "app-123").await;

    let req = Request::builder()
        .method("GET")
        .uri("/groups/nonexistent-id/references")
        .header(AUTHORIZATION, "Bearer test-token")
        .body(Body::empty())
        .unwrap();

    let resp = app.oneshot(req).await.unwrap();
    assert_eq!(resp.status(), StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn test_list_references_empty() {
    let (app, db) = create_test_app().await;
    
    create_test_token(&db, "test-token", "app-123").await;
    create_test_type(&db, "organization").await;
    let group_id = create_test_group(&db, "organization", "Test Group").await;

    let req = Request::builder()
        .method("GET")
        .uri(&format!("/groups/{}/references", group_id))
        .header(AUTHORIZATION, "Bearer test-token")
        .body(Body::empty())
        .unwrap();

    let resp = app.oneshot(req).await.unwrap();
    assert_eq!(resp.status(), StatusCode::OK);
    
    let body_bytes = axum::body::to_bytes(resp.into_body(), usize::MAX).await.unwrap();
    let response: Vec<serde_json::Value> = serde_json::from_slice(&body_bytes).unwrap();
    assert_eq!(response.len(), 0);
}

#[tokio::test]
async fn test_delete_reference_success() {
    let (app, db) = create_test_app().await;
    
    create_test_token(&db, "test-token", "app-123").await;
    create_test_type(&db, "organization").await;
    let group_id = create_test_group(&db, "organization", "Test Group").await;

    // Create reference first
    let body = serde_json::json!({
        "external_resource_id": "ext-123",
        "external_resource_type": "user"
    });
    let create_req = Request::builder()
        .method("POST")
        .uri(&format!("/groups/{}/references", group_id))
        .header(AUTHORIZATION, "Bearer test-token")
        .header(CONTENT_TYPE, "application/json")
        .body(Body::from(serde_json::to_string(&body).unwrap()))
        .unwrap();
    let create_resp = app.clone().oneshot(create_req).await.unwrap();
    let create_body_bytes = axum::body::to_bytes(create_resp.into_body(), usize::MAX).await.unwrap();
    let create_response: serde_json::Value = serde_json::from_slice(&create_body_bytes).unwrap();
    let reference_id = create_response["id"].as_str().unwrap();

    // Delete reference
    let req = Request::builder()
        .method("DELETE")
        .uri(&format!("/groups/{}/references/{}", group_id, reference_id))
        .header(AUTHORIZATION, "Bearer test-token")
        .body(Body::empty())
        .unwrap();

    let resp = app.oneshot(req).await.unwrap();
    assert_eq!(resp.status(), StatusCode::NO_CONTENT);
}

#[tokio::test]
async fn test_delete_reference_group_not_found() {
    let (app, db) = create_test_app().await;
    
    create_test_token(&db, "test-token", "app-123").await;

    let req = Request::builder()
        .method("DELETE")
        .uri("/groups/nonexistent-id/references/ref-123")
        .header(AUTHORIZATION, "Bearer test-token")
        .body(Body::empty())
        .unwrap();

    let resp = app.oneshot(req).await.unwrap();
    assert_eq!(resp.status(), StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn test_delete_reference_not_found() {
    let (app, db) = create_test_app().await;
    
    create_test_token(&db, "test-token", "app-123").await;
    create_test_type(&db, "organization").await;
    let group_id = create_test_group(&db, "organization", "Test Group").await;

    let req = Request::builder()
        .method("DELETE")
        .uri(&format!("/groups/{}/references/nonexistent-ref", group_id))
        .header(AUTHORIZATION, "Bearer test-token")
        .body(Body::empty())
        .unwrap();

    let resp = app.oneshot(req).await.unwrap();
    assert_eq!(resp.status(), StatusCode::NOT_FOUND);
}

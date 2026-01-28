// Integration tests for group management operations
use axum::{body::Body, http::{Request, StatusCode, header::AUTHORIZATION}};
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

// Helper to create a test type
async fn create_test_type(pool: &SqlitePool, code: &str, allowed_parents: Vec<&str>) {
    let allowed_parents_json = serde_json::to_string(&allowed_parents).unwrap();
    sqlx::query(
        "INSERT INTO resource_group_types (code, allowed_parent_types, owner_id, owner_type, created_at, updated_at) VALUES (?, ?, 'app-123', 'application', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP)"
    )
    .bind(code)
    .bind(allowed_parents_json)
    .execute(pool)
    .await
    .unwrap();
}

// @fdd-test:fdd-resource-group-feature-group-management-test-create-group-success:ph-1
// Tests success scenario: Application provides valid group data with valid parent-child type relationship, receives 201 Created with group data
#[tokio::test]
async fn test_create_group_success() {
    let (app, db) = create_test_app().await;
    
    create_test_token(&db, "test-token", "app-123").await;
    create_test_type(&db, "organization", vec![]).await;

    let body = serde_json::json!({
        "type_code": "organization",
        "name": "Test Organization"
    });

    let req = Request::builder()
        .method("POST")
        .uri("/groups")
        .header(AUTHORIZATION, "Bearer test-token")
        .header("content-type", "application/json")
        .body(Body::from(serde_json::to_string(&body).unwrap()))
        .unwrap();

    let resp = app.oneshot(req).await.unwrap();
    assert_eq!(resp.status(), StatusCode::CREATED);
    
    let headers = resp.headers();
    assert!(headers.get("location").is_some());
}

// @fdd-test:fdd-resource-group-feature-group-management-test-create-group-with-parent:ph-1
// Tests success scenario: Application creates root group (no parent), receives 201 Created
#[tokio::test]
async fn test_create_group_with_parent() {
    let (app, db) = create_test_app().await;
    
    create_test_token(&db, "test-token", "app-123").await;
    create_test_type(&db, "organization", vec![]).await;
    create_test_type(&db, "department", vec!["organization"]).await;

    // Create parent group
    let parent_body = serde_json::json!({
        "type_code": "organization",
        "name": "Parent Org"
    });
    let parent_req = Request::builder()
        .method("POST")
        .uri("/groups")
        .header(AUTHORIZATION, "Bearer test-token")
        .header("content-type", "application/json")
        .body(Body::from(serde_json::to_string(&parent_body).unwrap()))
        .unwrap();
    let parent_resp = app.clone().oneshot(parent_req).await.unwrap();
    assert_eq!(parent_resp.status(), StatusCode::CREATED);
    
    // Extract parent ID from response
    let parent_body_bytes = axum::body::to_bytes(parent_resp.into_body(), usize::MAX).await.unwrap();
    let parent_data: serde_json::Value = serde_json::from_slice(&parent_body_bytes).unwrap();
    let parent_id = parent_data["id"].as_str().unwrap();

    // Create child group
    let child_body = serde_json::json!({
        "type_code": "department",
        "name": "Child Department",
        "parent_id": parent_id
    });
    let child_req = Request::builder()
        .method("POST")
        .uri("/groups")
        .header(AUTHORIZATION, "Bearer test-token")
        .header("content-type", "application/json")
        .body(Body::from(serde_json::to_string(&child_body).unwrap()))
        .unwrap();
    let child_resp = app.oneshot(child_req).await.unwrap();
    let child_status = child_resp.status();
    if child_status != StatusCode::CREATED {
        let error_body = axum::body::to_bytes(child_resp.into_body(), usize::MAX).await.unwrap();
        eprintln!("Error response (status {}): {}", child_status, String::from_utf8_lossy(&error_body));
    }
    assert_eq!(child_status, StatusCode::CREATED, "Failed to create child group");
}

// @fdd-test:fdd-resource-group-feature-group-management-test-get-group-success:ph-1
// Tests success scenario: Application provides valid group ID, receives 200 OK with group data
#[tokio::test]
async fn test_get_group_success() {
    let (app, db) = create_test_app().await;
    
    create_test_token(&db, "test-token", "app-123").await;
    create_test_type(&db, "organization", vec![]).await;

    // Create group
    let create_body = serde_json::json!({
        "type_code": "organization",
        "name": "Test Org"
    });
    let create_req = Request::builder()
        .method("POST")
        .uri("/groups")
        .header(AUTHORIZATION, "Bearer test-token")
        .header("content-type", "application/json")
        .body(Body::from(serde_json::to_string(&create_body).unwrap()))
        .unwrap();
    let create_resp = app.clone().oneshot(create_req).await.unwrap();
    let group_data: serde_json::Value = serde_json::from_slice(
        &axum::body::to_bytes(create_resp.into_body(), usize::MAX).await.unwrap()
    ).unwrap();
    let group_id = group_data["id"].as_str().unwrap();

    // Get group
    let get_req = Request::builder()
        .method("GET")
        .uri(format!("/groups/{}", group_id))
        .header(AUTHORIZATION, "Bearer test-token")
        .body(Body::empty())
        .unwrap();
    let get_resp = app.oneshot(get_req).await.unwrap();
    assert_eq!(get_resp.status(), StatusCode::OK);
    
    let retrieved_data: serde_json::Value = serde_json::from_slice(
        &axum::body::to_bytes(get_resp.into_body(), usize::MAX).await.unwrap()
    ).unwrap();
    assert_eq!(retrieved_data["name"], "Test Org");
}

// @fdd-test:fdd-resource-group-feature-group-management-test-update-group-success:ph-1
// Tests success scenario: Application provides valid update data, receives 200 OK with updated group data
#[tokio::test]
async fn test_update_group_success() {
    let (app, db) = create_test_app().await;
    
    create_test_token(&db, "test-token", "app-123").await;
    create_test_type(&db, "organization", vec![]).await;

    // Create group
    let create_body = serde_json::json!({
        "type_code": "organization",
        "name": "Original Name"
    });
    let create_req = Request::builder()
        .method("POST")
        .uri("/groups")
        .header(AUTHORIZATION, "Bearer test-token")
        .header("content-type", "application/json")
        .body(Body::from(serde_json::to_string(&create_body).unwrap()))
        .unwrap();
    let create_resp = app.clone().oneshot(create_req).await.unwrap();
    let group_data: serde_json::Value = serde_json::from_slice(
        &axum::body::to_bytes(create_resp.into_body(), usize::MAX).await.unwrap()
    ).unwrap();
    let group_id = group_data["id"].as_str().unwrap();

    // Update group
    let update_body = serde_json::json!({
        "name": "Updated Name"
    });
    let update_req = Request::builder()
        .method("PATCH")
        .uri(format!("/groups/{}", group_id))
        .header(AUTHORIZATION, "Bearer test-token")
        .header("content-type", "application/json")
        .body(Body::from(serde_json::to_string(&update_body).unwrap()))
        .unwrap();
    let update_resp = app.clone().oneshot(update_req).await.unwrap();
    assert_eq!(update_resp.status(), StatusCode::OK);
    
    let updated_data: serde_json::Value = serde_json::from_slice(
        &axum::body::to_bytes(update_resp.into_body(), usize::MAX).await.unwrap()
    ).unwrap();
    assert_eq!(updated_data["name"], "Updated Name");
}

// @fdd-test:fdd-resource-group-feature-group-management-test-delete-group-success:ph-1
// Tests success scenario: Application deletes group with no children and no references, receives 204 No Content
#[tokio::test]
async fn test_delete_group_success() {
    let (app, db) = create_test_app().await;
    
    create_test_token(&db, "test-token", "app-123").await;
    create_test_type(&db, "organization", vec![]).await;

    // Create group
    let create_body = serde_json::json!({
        "type_code": "organization",
        "name": "To Delete"
    });
    let create_req = Request::builder()
        .method("POST")
        .uri("/groups")
        .header(AUTHORIZATION, "Bearer test-token")
        .header("content-type", "application/json")
        .body(Body::from(serde_json::to_string(&create_body).unwrap()))
        .unwrap();
    let create_resp = app.clone().oneshot(create_req).await.unwrap();
    let group_data: serde_json::Value = serde_json::from_slice(
        &axum::body::to_bytes(create_resp.into_body(), usize::MAX).await.unwrap()
    ).unwrap();
    let group_id = group_data["id"].as_str().unwrap();

    // Delete group
    let delete_req = Request::builder()
        .method("DELETE")
        .uri(format!("/groups/{}", group_id))
        .header(AUTHORIZATION, "Bearer test-token")
        .body(Body::empty())
        .unwrap();
    let delete_resp = app.clone().oneshot(delete_req).await.unwrap();
    assert_eq!(delete_resp.status(), StatusCode::NO_CONTENT);

    // Verify group is deleted
    let get_req = Request::builder()
        .method("GET")
        .uri(format!("/groups/{}", group_id))
        .header(AUTHORIZATION, "Bearer test-token")
        .body(Body::empty())
        .unwrap();
    let get_resp = app.oneshot(get_req).await.unwrap();
    assert_eq!(get_resp.status(), StatusCode::NOT_FOUND);
}

// @fdd-test:fdd-resource-group-feature-group-management-test-move-subtree-success:ph-1
// Tests success scenario: Application moves subtree to valid new parent with compatible types, receives 200 OK
#[tokio::test]
async fn test_move_group_success() {
    let (app, db) = create_test_app().await;
    
    create_test_token(&db, "test-token", "app-123").await;
    create_test_type(&db, "organization", vec![]).await;
    create_test_type(&db, "department", vec!["organization"]).await;

    // Create parent groups
    let org1_body = serde_json::json!({
        "type_code": "organization",
        "name": "Org 1"
    });
    let org1_req = Request::builder()
        .method("POST")
        .uri("/groups")
        .header(AUTHORIZATION, "Bearer test-token")
        .header("content-type", "application/json")
        .body(Body::from(serde_json::to_string(&org1_body).unwrap()))
        .unwrap();
    let org1_resp = app.clone().oneshot(org1_req).await.unwrap();
    let org1_data: serde_json::Value = serde_json::from_slice(
        &axum::body::to_bytes(org1_resp.into_body(), usize::MAX).await.unwrap()
    ).unwrap();
    let org1_id = org1_data["id"].as_str().unwrap();

    let org2_body = serde_json::json!({
        "type_code": "organization",
        "name": "Org 2"
    });
    let org2_req = Request::builder()
        .method("POST")
        .uri("/groups")
        .header(AUTHORIZATION, "Bearer test-token")
        .header("content-type", "application/json")
        .body(Body::from(serde_json::to_string(&org2_body).unwrap()))
        .unwrap();
    let org2_resp = app.clone().oneshot(org2_req).await.unwrap();
    let org2_data: serde_json::Value = serde_json::from_slice(
        &axum::body::to_bytes(org2_resp.into_body(), usize::MAX).await.unwrap()
    ).unwrap();
    let org2_id = org2_data["id"].as_str().unwrap();

    // Create department under org1
    let dept_body = serde_json::json!({
        "type_code": "department",
        "name": "Department",
        "parent_id": org1_id
    });
    let dept_req = Request::builder()
        .method("POST")
        .uri("/groups")
        .header(AUTHORIZATION, "Bearer test-token")
        .header("content-type", "application/json")
        .body(Body::from(serde_json::to_string(&dept_body).unwrap()))
        .unwrap();
    let dept_resp = app.clone().oneshot(dept_req).await.unwrap();
    assert_eq!(dept_resp.status(), StatusCode::CREATED);
    let dept_body_bytes = axum::body::to_bytes(dept_resp.into_body(), usize::MAX).await.unwrap();
    let dept_data: serde_json::Value = serde_json::from_slice(&dept_body_bytes).unwrap();
    let dept_id = dept_data["id"].as_str().unwrap();

    // Move department to org2
    let move_body = serde_json::json!({
        "new_parent_id": org2_id
    });
    let move_req = Request::builder()
        .method("POST")
        .uri(format!("/groups/{}/move", dept_id))
        .header(AUTHORIZATION, "Bearer test-token")
        .header("content-type", "application/json")
        .body(Body::from(serde_json::to_string(&move_body).unwrap()))
        .unwrap();
    let move_resp = app.oneshot(move_req).await.unwrap();
    assert_eq!(move_resp.status(), StatusCode::OK);
}

// @fdd-test:fdd-resource-group-feature-group-management-test-create-group-invalid-type:ph-1
// Tests error scenario: Invalid type code results in 400 Bad Request
#[tokio::test]
async fn test_create_group_invalid_type() {
    let (app, db) = create_test_app().await;
    
    create_test_token(&db, "test-token", "app-123").await;

    let body = serde_json::json!({
        "type_code": "nonexistent",
        "name": "Test"
    });

    let req = Request::builder()
        .method("POST")
        .uri("/groups")
        .header(AUTHORIZATION, "Bearer test-token")
        .header("content-type", "application/json")
        .body(Body::from(serde_json::to_string(&body).unwrap()))
        .unwrap();

    let resp = app.oneshot(req).await.unwrap();
    assert_eq!(resp.status(), StatusCode::BAD_REQUEST);
}

// @fdd-test:fdd-resource-group-feature-group-management-test-delete-group-with-children:ph-1
// Tests error scenario: Group has children results in 409 Conflict
#[tokio::test]
async fn test_delete_group_with_children() {
    let (app, db) = create_test_app().await;
    
    create_test_token(&db, "test-token", "app-123").await;
    create_test_type(&db, "organization", vec![]).await;
    create_test_type(&db, "department", vec!["organization"]).await;

    // Create parent group
    let parent_body = serde_json::json!({
        "type_code": "organization",
        "name": "Parent"
    });
    let parent_req = Request::builder()
        .method("POST")
        .uri("/groups")
        .header(AUTHORIZATION, "Bearer test-token")
        .header("content-type", "application/json")
        .body(Body::from(serde_json::to_string(&parent_body).unwrap()))
        .unwrap();
    let parent_resp = app.clone().oneshot(parent_req).await.unwrap();
    let parent_data: serde_json::Value = serde_json::from_slice(
        &axum::body::to_bytes(parent_resp.into_body(), usize::MAX).await.unwrap()
    ).unwrap();
    let parent_id = parent_data["id"].as_str().unwrap();

    // Create child group
    let child_body = serde_json::json!({
        "type_code": "department",
        "name": "Child",
        "parent_id": parent_id
    });
    let child_req = Request::builder()
        .method("POST")
        .uri("/groups")
        .header(AUTHORIZATION, "Bearer test-token")
        .header("content-type", "application/json")
        .body(Body::from(serde_json::to_string(&child_body).unwrap()))
        .unwrap();
    let child_resp = app.clone().oneshot(child_req).await.unwrap();
    assert_eq!(child_resp.status(), StatusCode::CREATED);

    // Try to delete parent (should fail because it has children)
    let delete_req = Request::builder()
        .method("DELETE")
        .uri(format!("/groups/{}", parent_id))
        .header(AUTHORIZATION, "Bearer test-token")
        .body(Body::empty())
        .unwrap();
    let delete_resp = app.oneshot(delete_req).await.unwrap();
    let delete_status = delete_resp.status();
    if delete_status != StatusCode::CONFLICT {
        let error_body = axum::body::to_bytes(delete_resp.into_body(), usize::MAX).await.unwrap();
        eprintln!("Unexpected status {}: {}", delete_status, String::from_utf8_lossy(&error_body));
    }
    assert_eq!(delete_status, StatusCode::CONFLICT);
}

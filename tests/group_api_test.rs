// Integration tests for group API error paths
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

#[tokio::test]
async fn test_create_group_type_not_found() {
    let (app, db) = create_test_app().await;
    create_test_token(&db, "test-token", "app-123").await;

    let body = serde_json::json!({
        "type_code": "unknown",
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

#[tokio::test]
async fn test_create_group_parent_not_found() {
    let (app, db) = create_test_app().await;
    create_test_token(&db, "test-token", "app-123").await;
    create_test_type(&db, "org", vec![]).await;

    let body = serde_json::json!({
        "type_code": "org",
        "name": "Test",
        "parent_id": "non-existent-id"
    });

    let req = Request::builder()
        .method("POST")
        .uri("/groups")
        .header(AUTHORIZATION, "Bearer test-token")
        .header("content-type", "application/json")
        .body(Body::from(serde_json::to_string(&body).unwrap()))
        .unwrap();

    let resp = app.oneshot(req).await.unwrap();
    assert_eq!(resp.status(), StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn test_create_group_type_incompatible() {
    let (app, db) = create_test_app().await;
    create_test_token(&db, "test-token", "app-123").await;
    create_test_type(&db, "org", vec![]).await;
    create_test_type(&db, "dept", vec!["org"]).await;

    // Create parent org
    let parent_body = serde_json::json!({
        "type_code": "org",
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

    // Try to create org under org (not allowed)
    let body = serde_json::json!({
        "type_code": "org",
        "name": "Child Org",
        "parent_id": parent_id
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

#[tokio::test]
async fn test_move_group_cycle_detected() {
    let (app, db) = create_test_app().await;
    create_test_token(&db, "test-token", "app-123").await;
    create_test_type(&db, "org", vec![]).await;
    create_test_type(&db, "dept", vec!["org"]).await;

    // Create Root -> Child
    let root_body = serde_json::json!({ "type_code": "org", "name": "Root" });
    let root_req = Request::builder().method("POST").uri("/groups").header(AUTHORIZATION, "Bearer test-token").header("content-type", "application/json").body(Body::from(serde_json::to_string(&root_body).unwrap())).unwrap();
    let root_resp = app.clone().oneshot(root_req).await.unwrap();
    let root_id = serde_json::from_slice::<serde_json::Value>(&axum::body::to_bytes(root_resp.into_body(), usize::MAX).await.unwrap()).unwrap()["id"].as_str().unwrap().to_string();

    let child_body = serde_json::json!({ "type_code": "dept", "name": "Child", "parent_id": root_id });
    let child_req = Request::builder().method("POST").uri("/groups").header(AUTHORIZATION, "Bearer test-token").header("content-type", "application/json").body(Body::from(serde_json::to_string(&child_body).unwrap())).unwrap();
    let child_resp = app.clone().oneshot(child_req).await.unwrap();
    let child_id = serde_json::from_slice::<serde_json::Value>(&axum::body::to_bytes(child_resp.into_body(), usize::MAX).await.unwrap()).unwrap()["id"].as_str().unwrap().to_string();

    // Try to move Root under Child
    let move_body = serde_json::json!({ "new_parent_id": child_id });
    let move_req = Request::builder()
        .method("POST")
        .uri(format!("/groups/{}/move", root_id))
        .header(AUTHORIZATION, "Bearer test-token")
        .header("content-type", "application/json")
        .body(Body::from(serde_json::to_string(&move_body).unwrap()))
        .unwrap();

    let resp = app.oneshot(move_req).await.unwrap();
    assert_eq!(resp.status(), StatusCode::BAD_REQUEST);
}

#[tokio::test]
async fn test_query_ancestors_not_found() {
    let (app, db) = create_test_app().await;
    create_test_token(&db, "test-token", "app-123").await;

    let req = Request::builder()
        .method("GET")
        .uri("/groups/non-existent-id/ancestors")
        .header(AUTHORIZATION, "Bearer test-token")
        .body(Body::empty())
        .unwrap();

    let resp = app.oneshot(req).await.unwrap();
    assert_eq!(resp.status(), StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn test_query_ancestors_invalid_depth() {
    let (app, db) = create_test_app().await;
    create_test_token(&db, "test-token", "app-123").await;
    create_test_type(&db, "org", vec![]).await;

    let body = serde_json::json!({ "type_code": "org", "name": "Test" });
    let req = Request::builder().method("POST").uri("/groups").header(AUTHORIZATION, "Bearer test-token").header("content-type", "application/json").body(Body::from(serde_json::to_string(&body).unwrap())).unwrap();
    let resp = app.clone().oneshot(req).await.unwrap();
    let id = serde_json::from_slice::<serde_json::Value>(&axum::body::to_bytes(resp.into_body(), usize::MAX).await.unwrap()).unwrap()["id"].as_str().unwrap().to_string();

    let req = Request::builder()
        .method("GET")
        .uri(format!("/groups/{}/ancestors?max_depth=-1", id))
        .header(AUTHORIZATION, "Bearer test-token")
        .body(Body::empty())
        .unwrap();

    let resp = app.oneshot(req).await.unwrap();
    assert_eq!(resp.status(), StatusCode::BAD_REQUEST);
}

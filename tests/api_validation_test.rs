use axum::{
    routing::post,
    Router,
    http::{Request, StatusCode, header::CONTENT_TYPE},
    body::Body,
};
use tower::ServiceExt;
use resource_group::api::validation::ValidatedJson;
use serde::Deserialize;

#[derive(Deserialize)]
struct TestPayload {
    name: String,
    age: u32,
}

async fn test_handler(ValidatedJson(payload): ValidatedJson<TestPayload>) -> String {
    format!("Hello {}, age {}", payload.name, payload.age)
}

fn app() -> Router {
    Router::new().route("/test", post(test_handler))
}

#[tokio::test]
async fn test_validated_json_success() {
    let app = app();
    
    let req = Request::builder()
        .method("POST")
        .uri("/test")
        .header(CONTENT_TYPE, "application/json")
        .body(Body::from(r#"{"name": "Test", "age": 30}"#))
        .unwrap();

    let resp = app.oneshot(req).await.unwrap();
    assert_eq!(resp.status(), StatusCode::OK);
}

#[tokio::test]
async fn test_validated_json_invalid_content_type() {
    let app = app();
    
    let req = Request::builder()
        .method("POST")
        .uri("/test")
        .header(CONTENT_TYPE, "text/plain")
        .body(Body::from(r#"{"name": "Test", "age": 30}"#))
        .unwrap();

    let resp = app.oneshot(req).await.unwrap();
    assert_eq!(resp.status(), StatusCode::BAD_REQUEST);
}

#[tokio::test]
async fn test_validated_json_invalid_json() {
    let app = app();
    
    let req = Request::builder()
        .method("POST")
        .uri("/test")
        .header(CONTENT_TYPE, "application/json")
        .body(Body::from(r#"{"name": "Test", "age": }"#)) // Invalid JSON
        .unwrap();

    let resp = app.oneshot(req).await.unwrap();
    assert_eq!(resp.status(), StatusCode::BAD_REQUEST);
}

#[tokio::test]
async fn test_validated_json_missing_field() {
    let app = app();
    
    let req = Request::builder()
        .method("POST")
        .uri("/test")
        .header(CONTENT_TYPE, "application/json")
        .body(Body::from(r#"{"name": "Test"}"#)) // Missing age
        .unwrap();

    let resp = app.oneshot(req).await.unwrap();
    assert_eq!(resp.status(), StatusCode::BAD_REQUEST);
    
    let body_bytes = axum::body::to_bytes(resp.into_body(), usize::MAX).await.unwrap();
    let body_str = String::from_utf8(body_bytes.to_vec()).unwrap();
    assert!(body_str.contains("missing field"));
}

#[tokio::test]
async fn test_validated_json_invalid_type() {
    let app = app();
    
    let req = Request::builder()
        .method("POST")
        .uri("/test")
        .header(CONTENT_TYPE, "application/json")
        .body(Body::from(r#"{"name": "Test", "age": "thirty"}"#)) // Invalid type for age
        .unwrap();

    let resp = app.oneshot(req).await.unwrap();
    assert_eq!(resp.status(), StatusCode::BAD_REQUEST);
    
    let body_bytes = axum::body::to_bytes(resp.into_body(), usize::MAX).await.unwrap();
    let body_str = String::from_utf8(body_bytes.to_vec()).unwrap();
    assert!(body_str.contains("invalid type"));
}

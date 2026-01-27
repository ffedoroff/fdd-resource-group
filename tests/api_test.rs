// fdd-begin fdd-resource-group-feature-rest-api-foundation-flow-authenticated-request:ph-1:inst-process-handler
// Integration tests for REST API foundation endpoints
use axum::{
    body::Body,
    http::{Request, StatusCode},
};
use resource_group::api::openapi;
use sqlx::SqlitePool;
use axum::ServiceExt;

// Helper to create test app
async fn create_test_app() -> axum::Router {
    let db = SqlitePool::connect("sqlite::memory:")
        .await
        .unwrap();

    sqlx::migrate!("./migrations")
        .run(&db)
        .await
        .unwrap();

    resource_group::create_app(db)
}

#[tokio::test]
async fn test_health_check() {
    let app = create_test_app().await;

    let response = app
        .oneshot(
            Request::builder()
                .uri("/health")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::OK);
}

#[tokio::test]
async fn test_openapi_endpoint() {
    let app = create_test_app().await;

    let response = app
        .oneshot(
            Request::builder()
                .uri("/openapi.yaml")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::OK);

    let headers = response.headers();
    assert_eq!(
        headers.get("content-type"),
        Some(&axum::http::HeaderValue::from_static("application/yaml"))
    );
}

#[tokio::test]
async fn test_openapi_spec_structure() {
    let spec = openapi::OpenApiSpec::generate();

    assert_eq!(spec.openapi, "3.0.0");
    assert_eq!(spec.info.title, "Resource Group API");
    assert_eq!(spec.info.version, "0.1.0");
    assert!(!spec.servers.is_empty());
    assert!(spec.components.security_schemes.get("bearerAuth").is_some());
    assert!(spec.components.schemas.get("ProblemDetails").is_some());
}

#[tokio::test]
async fn test_openapi_yaml_serialization() {
    let spec = openapi::OpenApiSpec::generate();
    let yaml = spec.to_yaml().unwrap();

    assert!(yaml.contains("openapi: 3.0.0"));
    assert!(yaml.contains("title: Resource Group API"));
    assert!(yaml.contains("bearerAuth"));
    assert!(yaml.contains("ProblemDetails"));
}
// fdd-end fdd-resource-group-feature-rest-api-foundation-flow-authenticated-request:ph-1:inst-process-handler

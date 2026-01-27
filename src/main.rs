// fdd-begin fdd-resource-group-feature-rest-api-foundation-flow-authenticated-request:ph-1:inst-receive-request
// fdd-begin fdd-resource-group-feature-rest-api-foundation-state-server:ph-1:inst-transition-init-ready
use std::net::SocketAddr;
use tracing_subscriber;

use resource_group::create_app;

#[tokio::main]
async fn main() {
    // Initialize tracing
    tracing_subscriber::fmt::init();

    // Connect to database
    let database_url = std::env::var("DATABASE_URL")
        .unwrap_or_else(|_| "sqlite:./resource-group.db".to_string());
    
    let db = sqlx::SqlitePool::connect(&database_url)
        .await
        .expect("Failed to connect to database");

    // Run migrations
    sqlx::migrate!("./migrations")
        .run(&db)
        .await
        .expect("Failed to run migrations");

    // Create application router
    let app = create_app(db);

    // Start server
    let addr = SocketAddr::from(([0, 0, 0, 0], 8080));
    tracing::info!("Server listening on {}", addr);
    
    let listener = tokio::net::TcpListener::bind(addr).await.unwrap();
    axum::serve(listener, app).await.unwrap();
}
// fdd-end fdd-resource-group-feature-rest-api-foundation-state-server:ph-1:inst-transition-init-ready
// fdd-end fdd-resource-group-feature-rest-api-foundation-flow-authenticated-request:ph-1:inst-receive-request

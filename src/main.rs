// @fdd-flow:fdd-resource-group-feature-rest-api-foundation-flow-authenticated-request:ph-1
// @fdd-state:fdd-resource-group-feature-rest-api-foundation-state-server:ph-1
// fdd-begin fdd-resource-group-feature-rest-api-foundation-flow-authenticated-request:ph-1:inst-receive-request
// fdd-begin fdd-resource-group-feature-rest-api-foundation-state-server:ph-1:inst-transition-init-ready
use std::net::SocketAddr;

use resource_group::create_app;
use sqlx::sqlite::SqliteConnectOptions;
use std::str::FromStr;

#[tokio::main]
async fn main() {
    // Initialize tracing
    tracing_subscriber::fmt::init();

    // Connect to database
    let database_url = std::env::var("DATABASE_URL")
        .unwrap_or_else(|_| "sqlite::resource-group.db".to_string());
    
    let mut options = SqliteConnectOptions::from_str(&database_url)
        .expect("Failed to parse database URL");
    options = options.create_if_missing(true);
    
    let db = sqlx::SqlitePool::connect_with(options)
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
    
    // Setup graceful shutdown signal
    let shutdown_signal = async {
        let ctrl_c = async {
            tokio::signal::ctrl_c()
                .await
                .expect("Failed to install Ctrl+C handler");
        };

        #[cfg(unix)]
        let terminate = async {
            tokio::signal::unix::signal(tokio::signal::unix::SignalKind::terminate())
                .expect("Failed to install signal handler")
                .recv()
                .await;
        };

        #[cfg(not(unix))]
        let terminate = std::future::pending::<()>();

        tokio::select! {
            _ = ctrl_c => {},
            _ = terminate => {},
        }
        
        tracing::info!("Shutdown signal received, starting graceful shutdown...");
    };
    
    // fdd-begin fdd-resource-group-feature-rest-api-foundation-state-server:ph-1:inst-transition-ready-shutdown
    tracing::info!("Server ready, waiting for requests or shutdown signal");
    // fdd-end fdd-resource-group-feature-rest-api-foundation-state-server:ph-1:inst-transition-ready-shutdown
    
    axum::serve(listener, app)
        .with_graceful_shutdown(shutdown_signal)
        .await
        .unwrap();
    
    // fdd-begin fdd-resource-group-feature-rest-api-foundation-state-server:ph-1:inst-transition-shutdown-init
    tracing::info!("Server shutdown complete");
    // fdd-end fdd-resource-group-feature-rest-api-foundation-state-server:ph-1:inst-transition-shutdown-init
}
// fdd-end fdd-resource-group-feature-rest-api-foundation-state-server:ph-1:inst-transition-init-ready
// fdd-end fdd-resource-group-feature-rest-api-foundation-flow-authenticated-request:ph-1:inst-receive-request

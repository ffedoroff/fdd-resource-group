// @fdd-req:fdd-resource-group-feature-rest-api-foundation-req-http-server:ph-1
// @fdd-flow:fdd-resource-group-feature-rest-api-foundation-flow-authenticated-request:ph-1
// @fdd-state:fdd-resource-group-feature-rest-api-foundation-state-server:ph-1
// fdd-begin fdd-resource-group-feature-rest-api-foundation-req-http-server:ph-1:inst-server-initialization
// fdd-begin fdd-resource-group-feature-rest-api-foundation-flow-authenticated-request:ph-1:inst-receive-request
// fdd-begin fdd-resource-group-feature-rest-api-foundation-state-server:ph-1:inst-transition-init-ready
use std::net::SocketAddr;

use resource_group::create_app;
use sqlx::sqlite::SqliteConnectOptions;
use std::str::FromStr;

/// Startup error type for graceful error handling
#[derive(Debug)]
enum StartupError {
    DatabaseUrlParse(String),
    DatabaseConnection(String),
    Migration(String),
    ServerBind(String),
    ServerServe(String),
}

impl std::fmt::Display for StartupError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            StartupError::DatabaseUrlParse(msg) => write!(f, "Failed to parse database URL: {}", msg),
            StartupError::DatabaseConnection(msg) => write!(f, "Failed to connect to database: {}", msg),
            StartupError::Migration(msg) => write!(f, "Failed to run migrations: {}", msg),
            StartupError::ServerBind(msg) => write!(f, "Failed to bind server address: {}", msg),
            StartupError::ServerServe(msg) => write!(f, "Server error: {}", msg),
        }
    }
}

impl std::error::Error for StartupError {}

#[tokio::main]
async fn main() {
    // Initialize tracing
    tracing_subscriber::fmt::init();

    if let Err(e) = run_server().await {
        tracing::error!("Fatal error during startup: {}", e);
        eprintln!("Fatal error: {}", e);
        std::process::exit(1);
    }
}

async fn run_server() -> Result<(), StartupError> {
    // Connect to database
    let database_url = std::env::var("DATABASE_URL")
        .unwrap_or_else(|_| "sqlite::resource-group.db".to_string());
    
    let mut options = SqliteConnectOptions::from_str(&database_url)
        .map_err(|e| StartupError::DatabaseUrlParse(e.to_string()))?;
    options = options.create_if_missing(true);
    
    let db = sqlx::SqlitePool::connect_with(options)
        .await
        .map_err(|e| StartupError::DatabaseConnection(e.to_string()))?;

    // Run migrations
    sqlx::migrate!("./migrations")
        .run(&db)
        .await
        .map_err(|e| StartupError::Migration(e.to_string()))?;

    // Create application router
    let app = create_app(db);

    // Start server
    let addr = SocketAddr::from(([0, 0, 0, 0], 8080));
    tracing::info!("Server listening on {}", addr);
    
    let listener = tokio::net::TcpListener::bind(addr)
        .await
        .map_err(|e| StartupError::ServerBind(e.to_string()))?;
    
    // Setup graceful shutdown signal
    let shutdown_signal = async {
        let ctrl_c = async {
            if let Err(e) = tokio::signal::ctrl_c().await {
                tracing::warn!("Failed to install Ctrl+C handler: {}", e);
            }
        };

        #[cfg(unix)]
        let terminate = async {
            match tokio::signal::unix::signal(tokio::signal::unix::SignalKind::terminate()) {
                Ok(mut signal) => {
                    signal.recv().await;
                }
                Err(e) => {
                    tracing::warn!("Failed to install terminate signal handler: {}", e);
                }
            }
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
        .map_err(|e| StartupError::ServerServe(e.to_string()))?;
    
    // fdd-begin fdd-resource-group-feature-rest-api-foundation-state-server:ph-1:inst-transition-shutdown-init
    tracing::info!("Server shutdown complete");
    // fdd-end fdd-resource-group-feature-rest-api-foundation-state-server:ph-1:inst-transition-shutdown-init
    
    Ok(())
}
// fdd-end fdd-resource-group-feature-rest-api-foundation-state-server:ph-1:inst-transition-init-ready
// fdd-end fdd-resource-group-feature-rest-api-foundation-flow-authenticated-request:ph-1:inst-receive-request
// fdd-end fdd-resource-group-feature-rest-api-foundation-req-http-server:ph-1:inst-server-initialization

// @fdd-algo:fdd-resource-group-feature-rest-api-foundation-algo-authenticate-token:ph-2
// @fdd-req:fdd-resource-group-feature-rest-api-foundation-req-authentication:ph-2
// @fdd-flow:fdd-resource-group-feature-rest-api-foundation-flow-authenticated-request:ph-2
// fdd-begin fdd-resource-group-feature-rest-api-foundation-algo-authenticate-token:ph-2:inst-extract-token-string
// fdd-begin fdd-resource-group-feature-rest-api-foundation-req-authentication:ph-2:inst-extract-token
// fdd-begin fdd-resource-group-feature-rest-api-foundation-flow-authenticated-request:ph-2:inst-extract-token
use axum::{
    extract::Request,
    http::{header::AUTHORIZATION, StatusCode},
    middleware::Next,
    response::{IntoResponse, Response},
};
use sha2::{Digest, Sha256};
use sqlx::SqlitePool;

use crate::error::ProblemDetails;

/// Extract application_id from request extensions (set by auth middleware)
pub fn get_application_id(request: &Request) -> Option<String> {
    request.extensions().get::<String>().cloned()
}

/// Authentication middleware that extracts and validates Bearer tokens
pub async fn auth_middleware(
    axum::extract::State(db): axum::extract::State<SqlitePool>,
    mut request: Request,
    next: Next,
) -> Response {
    // Extract Authorization header
    let auth_header = request
        .headers()
        .get(AUTHORIZATION)
        .and_then(|h| h.to_str().ok());

    // Check if header is present
    let auth_header = match auth_header {
        Some(header) => header,
        None => {
            return ProblemDetails::new(
                "https://example.com/probs/unauthorized".to_string(),
                "Authentication Required".to_string(),
                StatusCode::UNAUTHORIZED,
                "Missing Authorization header".to_string(),
            )
            .into_response();
        }
    };

    // Check Bearer token format
    if !auth_header.starts_with("Bearer ") {
        return ProblemDetails::new(
            "https://example.com/probs/invalid-token-format".to_string(),
            "Invalid Token Format".to_string(),
            StatusCode::UNAUTHORIZED,
            "Authorization header must be in format: Bearer <token>".to_string(),
        )
        .into_response();
    }

    // Extract token string
    let token = match auth_header.strip_prefix("Bearer ") {
        Some(token) => token.trim(),
        None => {
            // This should never happen since we checked starts_with("Bearer ") above
            // But handle gracefully to avoid panic
            return ProblemDetails::new(
                "https://example.com/probs/invalid-token-format".to_string(),
                "Invalid Token Format".to_string(),
                StatusCode::UNAUTHORIZED,
                "Authorization header must be in format: Bearer <token>".to_string(),
            )
            .into_response();
        }
    };

    // Check if token is empty
    if token.is_empty() {
        return ProblemDetails::new(
            "https://example.com/probs/invalid-token-format".to_string(),
            "Invalid Token Format".to_string(),
            StatusCode::UNAUTHORIZED,
            "Token cannot be empty".to_string(),
        )
        .into_response();
    }

    // Compute SHA-256 hash of token
    let mut hasher = Sha256::new();
    hasher.update(token.as_bytes());
    let token_hash = format!("{:x}", hasher.finalize());

    // Query database for token
    #[derive(sqlx::FromRow)]
    struct TokenRecord {
        application_id: String,
        expires_at: chrono::DateTime<chrono::Utc>,
        revoked_at: Option<chrono::DateTime<chrono::Utc>>,
    }

    let token_record = match sqlx::query_as::<_, TokenRecord>(
        "SELECT application_id, expires_at, revoked_at FROM access_tokens WHERE token_hash = ?"
    )
    .bind(&token_hash)
    .fetch_optional(&db)
    .await
    {
        Ok(record) => record,
        Err(e) => {
            return ProblemDetails::new(
                "https://example.com/probs/internal-error".to_string(),
                "Internal Server Error".to_string(),
                StatusCode::INTERNAL_SERVER_ERROR,
                format!("Database error: {}", e),
            )
            .into_response();
        }
    };

    // Check if token exists
    let token_record = match token_record {
        Some(record) => record,
        None => {
            return ProblemDetails::new(
                "https://example.com/probs/invalid-token".to_string(),
                "Invalid or Expired Token".to_string(),
                StatusCode::UNAUTHORIZED,
                "Token not found".to_string(),
            )
            .into_response();
        }
    };

    // Check if token is revoked
    if token_record.revoked_at.is_some() {
        return ProblemDetails::new(
            "https://example.com/probs/invalid-token".to_string(),
            "Invalid or Expired Token".to_string(),
            StatusCode::UNAUTHORIZED,
            "Token revoked".to_string(),
        )
        .into_response();
    }

    // Check if token is expired
    let now = chrono::Utc::now().timestamp();
    if token_record.expires_at.timestamp() < now {
        return ProblemDetails::new(
            "https://example.com/probs/invalid-token".to_string(),
            "Invalid or Expired Token".to_string(),
            StatusCode::UNAUTHORIZED,
            "Token expired".to_string(),
        )
        .into_response();
    }

    // Attach application_id to request extensions
    request.extensions_mut().insert(token_record.application_id);

    // Continue to next middleware/handler
    next.run(request).await
}
// fdd-end fdd-resource-group-feature-rest-api-foundation-flow-authenticated-request:ph-2:inst-extract-token
// fdd-end fdd-resource-group-feature-rest-api-foundation-req-authentication:ph-2:inst-extract-token
// fdd-end fdd-resource-group-feature-rest-api-foundation-algo-authenticate-token:ph-2:inst-extract-token-string

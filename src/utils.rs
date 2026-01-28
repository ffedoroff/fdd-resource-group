// Utility functions for common operations

use crate::error::ProblemDetails;
use axum::http::StatusCode;
use chrono::{DateTime, Utc};

/// Parse RFC3339 timestamp string to UTC DateTime with proper error handling
pub fn parse_rfc3339_timestamp(timestamp_str: &str) -> Result<DateTime<Utc>, Box<ProblemDetails>> {
    chrono::DateTime::parse_from_rfc3339(timestamp_str)
        .map(|dt| dt.with_timezone(&Utc))
        .map_err(|e| {
            Box::new(ProblemDetails::new(
                "https://example.com/probs/internal-error".to_string(),
                "Internal Server Error".to_string(),
                StatusCode::INTERNAL_SERVER_ERROR,
                format!("Invalid timestamp format in database: {}", e),
            ))
        })
}

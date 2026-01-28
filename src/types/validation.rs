// Validation logic for type management

use crate::error::ProblemDetails;
use axum::http::StatusCode;

/// Validate type code format: 1-63 characters, no spaces
// @fdd-algo:fdd-resource-group-feature-type-management-algo-validate-code-format:ph-2
pub fn validate_type_code_format(code: &str) -> Result<(), Box<ProblemDetails>> {
    if code.is_empty() {
        return Err(Box::new(ProblemDetails::new(
            "https://example.com/probs/validation-error".to_string(),
            "Validation Error".to_string(),
            StatusCode::BAD_REQUEST,
            "Type code cannot be empty".to_string(),
        )));
    }

    if code.len() > 63 {
        return Err(Box::new(ProblemDetails::new(
            "https://example.com/probs/validation-error".to_string(),
            "Validation Error".to_string(),
            StatusCode::BAD_REQUEST,
            "Type code must be 1-63 characters".to_string(),
        )));
    }

    if code.contains(' ') {
        return Err(Box::new(ProblemDetails::new(
            "https://example.com/probs/validation-error".to_string(),
            "Validation Error".to_string(),
            StatusCode::BAD_REQUEST,
            "Type code must not contain spaces".to_string(),
        )));
    }

    Ok(())
}

/// Check if type code already exists (case-insensitive)
pub async fn check_type_code_exists(
    db: &sqlx::SqlitePool,
    code: &str,
) -> Result<bool, sqlx::Error> {
    let result = sqlx::query_scalar::<_, i64>(
        "SELECT COUNT(*) FROM resource_group_types WHERE UPPER(code) = UPPER(?)",
    )
    .bind(code)
    .fetch_one(db)
    .await?;

    Ok(result > 0)
}

/// Validate that all parent types exist
// @fdd-algo:fdd-resource-group-feature-type-management-algo-validate-parent-types:ph-2
pub async fn validate_parent_types(
    db: &sqlx::SqlitePool,
    parent_type_codes: &[String],
) -> Result<(), ProblemDetails> {
    for parent_code in parent_type_codes {
        let exists = sqlx::query_scalar::<_, i64>(
            "SELECT COUNT(*) FROM resource_group_types WHERE code = ?",
        )
        .bind(parent_code)
        .fetch_one(db)
        .await
        .map_err(|e| {
            ProblemDetails::new(
                "https://example.com/probs/internal-error".to_string(),
                "Internal Server Error".to_string(),
                StatusCode::INTERNAL_SERVER_ERROR,
                format!("Database error: {}", e),
            )
        })?;

        if exists == 0 {
            return Err(ProblemDetails::new(
                "https://example.com/probs/validation-error".to_string(),
                "Validation Error".to_string(),
                StatusCode::BAD_REQUEST,
                format!("Parent type does not exist: {}", parent_code),
            ));
        }
    }

    Ok(())
}

/// Check if type is owned by the given application
// @fdd-algo:fdd-resource-group-feature-type-management-algo-check-ownership:ph-2
pub async fn check_type_ownership(
    db: &sqlx::SqlitePool,
    type_code: &str,
    application_id: &str,
) -> Result<bool, sqlx::Error> {
    let result = sqlx::query_scalar::<_, i64>(
        "SELECT COUNT(*) FROM resource_group_types WHERE code = ? AND owner_id = ? AND owner_type = 'application'",
    )
    .bind(type_code)
    .bind(application_id)
    .fetch_one(db)
    .await?;

    Ok(result > 0)
}

/// Check if type is in use (has resource groups)
// @fdd-algo:fdd-resource-group-feature-type-management-algo-check-type-in-use:ph-1
pub async fn check_type_in_use(
    db: &sqlx::SqlitePool,
    type_code: &str,
) -> Result<bool, sqlx::Error> {
    let result = sqlx::query_scalar::<_, i64>(
        "SELECT COUNT(*) FROM resource_groups WHERE type_code = ?",
    )
    .bind(type_code)
    .fetch_one(db)
    .await?;

    Ok(result > 0)
}

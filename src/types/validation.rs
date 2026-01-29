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

#[cfg(test)]
mod tests {
    use super::*;
    use sqlx::SqlitePool;

    async fn setup_test_db() -> SqlitePool {
        let pool = SqlitePool::connect("sqlite::memory:").await.unwrap();
        sqlx::migrate!("./migrations").run(&pool).await.unwrap();
        pool
    }

    #[test]
    fn test_validate_type_code_format_success() {
        assert!(validate_type_code_format("valid-code").is_ok());
        assert!(validate_type_code_format("a").is_ok());
        assert!(validate_type_code_format(&"a".repeat(63)).is_ok());
    }

    #[test]
    fn test_validate_type_code_format_empty() {
        let result = validate_type_code_format("");
        assert!(result.is_err());
        let err = result.unwrap_err();
        assert_eq!(err.status, StatusCode::BAD_REQUEST);
        assert!(err.detail.contains("empty"));
    }

    #[test]
    fn test_validate_type_code_format_too_long() {
        let result = validate_type_code_format(&"a".repeat(64));
        assert!(result.is_err());
        let err = result.unwrap_err();
        assert_eq!(err.status, StatusCode::BAD_REQUEST);
        assert!(err.detail.contains("1-63"));
    }

    #[test]
    fn test_validate_type_code_format_with_spaces() {
        let result = validate_type_code_format("invalid code");
        assert!(result.is_err());
        let err = result.unwrap_err();
        assert_eq!(err.status, StatusCode::BAD_REQUEST);
        assert!(err.detail.contains("spaces"));
    }

    #[tokio::test]
    async fn test_check_type_code_exists_found() {
        let pool = setup_test_db().await;
        
        sqlx::query(
            "INSERT INTO resource_group_types (code, allowed_parent_types, owner_id, owner_type, created_at, updated_at) VALUES (?, ?, ?, ?, CURRENT_TIMESTAMP, CURRENT_TIMESTAMP)"
        )
        .bind("test-type")
        .bind("[]")
        .bind("app-123")
        .bind("application")
        .execute(&pool)
        .await
        .unwrap();

        let exists = check_type_code_exists(&pool, "test-type").await.unwrap();
        assert!(exists);
    }

    #[tokio::test]
    async fn test_check_type_code_exists_not_found() {
        let pool = setup_test_db().await;
        
        let exists = check_type_code_exists(&pool, "nonexistent").await.unwrap();
        assert!(!exists);
    }

    #[tokio::test]
    async fn test_check_type_code_exists_case_insensitive() {
        let pool = setup_test_db().await;
        
        sqlx::query(
            "INSERT INTO resource_group_types (code, allowed_parent_types, owner_id, owner_type, created_at, updated_at) VALUES (?, ?, ?, ?, CURRENT_TIMESTAMP, CURRENT_TIMESTAMP)"
        )
        .bind("Test-Type")
        .bind("[]")
        .bind("app-123")
        .bind("application")
        .execute(&pool)
        .await
        .unwrap();

        let exists = check_type_code_exists(&pool, "test-type").await.unwrap();
        assert!(exists);
    }

    #[tokio::test]
    async fn test_validate_parent_types_success() {
        let pool = setup_test_db().await;
        
        sqlx::query(
            "INSERT INTO resource_group_types (code, allowed_parent_types, owner_id, owner_type, created_at, updated_at) VALUES (?, ?, ?, ?, CURRENT_TIMESTAMP, CURRENT_TIMESTAMP)"
        )
        .bind("parent-type")
        .bind("[]")
        .bind("app-123")
        .bind("application")
        .execute(&pool)
        .await
        .unwrap();

        let result = validate_parent_types(&pool, &["parent-type".to_string()]).await;
        assert!(result.is_ok());
    }

    #[tokio::test]
    async fn test_validate_parent_types_not_found() {
        let pool = setup_test_db().await;
        
        let result = validate_parent_types(&pool, &["nonexistent".to_string()]).await;
        assert!(result.is_err());
        let err = result.unwrap_err();
        assert_eq!(err.status, StatusCode::BAD_REQUEST);
        assert!(err.detail.contains("does not exist"));
    }

    #[tokio::test]
    async fn test_validate_parent_types_multiple() {
        let pool = setup_test_db().await;
        
        for code in ["parent1", "parent2"] {
            sqlx::query(
                "INSERT INTO resource_group_types (code, allowed_parent_types, owner_id, owner_type, created_at, updated_at) VALUES (?, ?, ?, ?, CURRENT_TIMESTAMP, CURRENT_TIMESTAMP)"
            )
            .bind(code)
            .bind("[]")
            .bind("app-123")
            .bind("application")
            .execute(&pool)
            .await
            .unwrap();
        }

        let result = validate_parent_types(&pool, &["parent1".to_string(), "parent2".to_string()]).await;
        assert!(result.is_ok());
    }

    #[tokio::test]
    async fn test_check_type_ownership_true() {
        let pool = setup_test_db().await;
        
        sqlx::query(
            "INSERT INTO resource_group_types (code, allowed_parent_types, owner_id, owner_type, created_at, updated_at) VALUES (?, ?, ?, ?, CURRENT_TIMESTAMP, CURRENT_TIMESTAMP)"
        )
        .bind("test-type")
        .bind("[]")
        .bind("app-123")
        .bind("application")
        .execute(&pool)
        .await
        .unwrap();

        let is_owner = check_type_ownership(&pool, "test-type", "app-123").await.unwrap();
        assert!(is_owner);
    }

    #[tokio::test]
    async fn test_check_type_ownership_false() {
        let pool = setup_test_db().await;
        
        sqlx::query(
            "INSERT INTO resource_group_types (code, allowed_parent_types, owner_id, owner_type, created_at, updated_at) VALUES (?, ?, ?, ?, CURRENT_TIMESTAMP, CURRENT_TIMESTAMP)"
        )
        .bind("test-type")
        .bind("[]")
        .bind("app-123")
        .bind("application")
        .execute(&pool)
        .await
        .unwrap();

        let is_owner = check_type_ownership(&pool, "test-type", "app-456").await.unwrap();
        assert!(!is_owner);
    }

    #[tokio::test]
    async fn test_check_type_in_use_true() {
        let pool = setup_test_db().await;
        
        sqlx::query(
            "INSERT INTO resource_group_types (code, allowed_parent_types, owner_id, owner_type, created_at, updated_at) VALUES (?, ?, ?, ?, CURRENT_TIMESTAMP, CURRENT_TIMESTAMP)"
        )
        .bind("test-type")
        .bind("[]")
        .bind("app-123")
        .bind("application")
        .execute(&pool)
        .await
        .unwrap();

        let group_id = uuid::Uuid::new_v4().to_string();
        sqlx::query(
            "INSERT INTO resource_groups (id, type_code, name, created_at, updated_at) VALUES (?, ?, ?, CURRENT_TIMESTAMP, CURRENT_TIMESTAMP)"
        )
        .bind(&group_id)
        .bind("test-type")
        .bind("Test Group")
        .execute(&pool)
        .await
        .unwrap();

        let in_use = check_type_in_use(&pool, "test-type").await.unwrap();
        assert!(in_use);
    }

    #[tokio::test]
    async fn test_check_type_in_use_false() {
        let pool = setup_test_db().await;
        
        sqlx::query(
            "INSERT INTO resource_group_types (code, allowed_parent_types, owner_id, owner_type, created_at, updated_at) VALUES (?, ?, ?, ?, CURRENT_TIMESTAMP, CURRENT_TIMESTAMP)"
        )
        .bind("test-type")
        .bind("[]")
        .bind("app-123")
        .bind("application")
        .execute(&pool)
        .await
        .unwrap();

        let in_use = check_type_in_use(&pool, "test-type").await.unwrap();
        assert!(!in_use);
    }
}

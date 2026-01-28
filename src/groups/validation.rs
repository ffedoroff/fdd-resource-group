// Validation functions for group management

use sqlx::SqlitePool;
use crate::error::ProblemDetails;
use axum::http::StatusCode;

/// Validate type compatibility between child and parent types
// @fdd-algo:fdd-resource-group-feature-group-management-algo-validate-type-compatibility:ph-2
// fdd-begin fdd-resource-group-feature-group-management-algo-validate-type-compatibility:ph-2:inst-db-get-allowed-parents
pub async fn validate_type_compatibility(
    db: &SqlitePool,
    child_type_code: &str,
    parent_type_code: &str,
) -> Result<bool, ProblemDetails> {
    // fdd-begin fdd-resource-group-feature-group-management-algo-validate-type-compatibility:ph-2:inst-check-type-found
    let allowed_parents_json = match sqlx::query_scalar::<_, Option<String>>(
        "SELECT allowed_parent_types FROM resource_group_types WHERE code = ?",
    )
    .bind(child_type_code)
    .fetch_one(db)
    .await
    {
        Ok(Some(json)) => json,
        Ok(None) => {
            return Err(ProblemDetails::new(
                "https://example.com/probs/validation-error".to_string(),
                "Validation Error".to_string(),
                StatusCode::BAD_REQUEST,
                format!("Type not found: {}", child_type_code),
            ));
        }
        Err(e) => {
            return Err(ProblemDetails::new(
                "https://example.com/probs/internal-error".to_string(),
                "Internal Error".to_string(),
                StatusCode::INTERNAL_SERVER_ERROR,
                format!("Database error: {}", e),
            ));
        }
    };
    // fdd-end fdd-resource-group-feature-group-management-algo-validate-type-compatibility:ph-2:inst-check-type-found

    // fdd-begin fdd-resource-group-feature-group-management-algo-validate-type-compatibility:ph-2:inst-parse-allowed-parents
    let allowed_parent_types: Vec<String> = serde_json::from_str(&allowed_parents_json)
        .unwrap_or_default();
    // fdd-end fdd-resource-group-feature-group-management-algo-validate-type-compatibility:ph-2:inst-parse-allowed-parents

    // fdd-begin fdd-resource-group-feature-group-management-algo-validate-type-compatibility:ph-2:inst-check-parent-in-list
    // fdd-begin fdd-resource-group-feature-group-management-algo-validate-type-compatibility:ph-2:inst-return-compatible
    if allowed_parent_types.contains(&parent_type_code.to_string()) {
        return Ok(true);
    }
    // fdd-end fdd-resource-group-feature-group-management-algo-validate-type-compatibility:ph-2:inst-return-compatible
    // fdd-end fdd-resource-group-feature-group-management-algo-validate-type-compatibility:ph-2:inst-check-parent-in-list

    // fdd-begin fdd-resource-group-feature-group-management-algo-validate-type-compatibility:ph-2:inst-return-incompatible
    Ok(false)
    // fdd-end fdd-resource-group-feature-group-management-algo-validate-type-compatibility:ph-2:inst-return-incompatible
}
// fdd-end fdd-resource-group-feature-group-management-algo-validate-type-compatibility:ph-2:inst-db-get-allowed-parents

/// Check hierarchy depth constraint
// @fdd-algo:fdd-resource-group-feature-group-management-algo-check-depth:ph-3
// fdd-begin fdd-resource-group-feature-group-management-algo-check-depth:ph-3:inst-db-get-max-depth
pub async fn check_hierarchy_depth(
    db: &SqlitePool,
    parent_id: Option<&str>,
    max_depth: u32,
) -> Result<bool, ProblemDetails> {
    // fdd-begin fdd-resource-group-feature-group-management-algo-check-depth:ph-3:inst-check-depth-result
    let current_depth = if let Some(pid) = parent_id {
        match sqlx::query_scalar::<_, Option<i64>>(
            "SELECT MAX(depth) FROM closure_table WHERE descendant_id = ?",
        )
        .bind(pid)
        .fetch_one(db)
        .await
        {
            Ok(Some(depth)) => depth as u32,
            Ok(None) => 0,
            Err(e) => {
                return Err(ProblemDetails::new(
                    "https://example.com/probs/internal-error".to_string(),
                    "Internal Error".to_string(),
                    StatusCode::INTERNAL_SERVER_ERROR,
                    format!("Database error: {}", e),
                ));
            }
        }
    } else {
        0
    };

    if current_depth + 1 > max_depth {
        return Ok(false);
    }
    // fdd-end fdd-resource-group-feature-group-management-algo-check-depth:ph-3:inst-check-depth-result

    // fdd-begin fdd-resource-group-feature-group-management-algo-check-depth:ph-3:inst-return-depth-ok
    Ok(true)
    // fdd-end fdd-resource-group-feature-group-management-algo-check-depth:ph-3:inst-return-depth-ok
}
// fdd-end fdd-resource-group-feature-group-management-algo-check-depth:ph-3:inst-db-get-max-depth

/// Check hierarchy width constraint
// @fdd-algo:fdd-resource-group-feature-group-management-algo-check-width:ph-3
// fdd-begin fdd-resource-group-feature-group-management-algo-check-width:ph-3:inst-db-count-children
pub async fn check_hierarchy_width(
    db: &SqlitePool,
    parent_id: Option<&str>,
    max_width: Option<u32>,
) -> Result<bool, ProblemDetails> {
    // fdd-begin fdd-resource-group-feature-group-management-algo-check-width:ph-3:inst-check-width-result
    if let Some(max_w) = max_width {
        if let Some(pid) = parent_id {
            let child_count = match sqlx::query_scalar::<_, i64>(
                "SELECT COUNT(*) FROM resource_groups WHERE parent_id = ?",
            )
            .bind(pid)
            .fetch_one(db)
            .await
            {
                Ok(count) => count as u32,
                Err(e) => {
                    return Err(ProblemDetails::new(
                        "https://example.com/probs/internal-error".to_string(),
                        "Internal Error".to_string(),
                        StatusCode::INTERNAL_SERVER_ERROR,
                        format!("Database error: {}", e),
                    ));
                }
            };

            if child_count >= max_w {
                return Ok(false);
            }
        }
    }
    // fdd-end fdd-resource-group-feature-group-management-algo-check-width:ph-3:inst-check-width-result

    // fdd-begin fdd-resource-group-feature-group-management-algo-check-width:ph-3:inst-return-width-ok
    Ok(true)
    // fdd-end fdd-resource-group-feature-group-management-algo-check-width:ph-3:inst-return-width-ok
}
// fdd-end fdd-resource-group-feature-group-management-algo-check-width:ph-3:inst-db-count-children

/// Detect cycle in hierarchy (check if new_parent is descendant of group)
// @fdd-algo:fdd-resource-group-feature-group-management-algo-detect-cycle:ph-3
// fdd-begin fdd-resource-group-feature-group-management-algo-detect-cycle:ph-3:inst-db-get-descendants
pub async fn detect_cycle(
    db: &SqlitePool,
    group_id: &str,
    new_parent_id: &str,
) -> Result<bool, ProblemDetails> {
    // fdd-begin fdd-resource-group-feature-group-management-algo-detect-cycle:ph-3:inst-check-parent-in-descendants
    let descendants: Vec<String> = match sqlx::query_scalar::<_, String>(
        "SELECT descendant_id FROM closure_table WHERE ancestor_id = ? AND depth > 0",
    )
    .bind(group_id)
    .fetch_all(db)
    .await
    {
        Ok(descendants) => descendants,
        Err(e) => {
            return Err(ProblemDetails::new(
                "https://example.com/probs/internal-error".to_string(),
                "Internal Error".to_string(),
                StatusCode::INTERNAL_SERVER_ERROR,
                format!("Database error: {}", e),
            ));
        }
    };

    if descendants.contains(&new_parent_id.to_string()) {
        // fdd-begin fdd-resource-group-feature-group-management-algo-detect-cycle:ph-3:inst-return-cycle-detected
        return Ok(true);
        // fdd-end fdd-resource-group-feature-group-management-algo-detect-cycle:ph-3:inst-return-cycle-detected
    }
    // fdd-end fdd-resource-group-feature-group-management-algo-detect-cycle:ph-3:inst-check-parent-in-descendants

    // fdd-begin fdd-resource-group-feature-group-management-algo-detect-cycle:ph-3:inst-return-no-cycle
    Ok(false)
    // fdd-end fdd-resource-group-feature-group-management-algo-detect-cycle:ph-3:inst-return-no-cycle
}
// fdd-end fdd-resource-group-feature-group-management-algo-detect-cycle:ph-3:inst-db-get-descendants

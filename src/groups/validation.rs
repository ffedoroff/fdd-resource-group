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
            // fdd-begin fdd-resource-group-feature-group-management-algo-validate-type-compatibility:ph-2:inst-return-type-not-found
            return Err(ProblemDetails::new(
                "https://example.com/probs/validation-error".to_string(),
                "Validation Error".to_string(),
                StatusCode::BAD_REQUEST,
                format!("Type not found: {}", child_type_code),
            ));
            // fdd-end fdd-resource-group-feature-group-management-algo-validate-type-compatibility:ph-2:inst-return-type-not-found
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
    let allowed_parent_types: Vec<String> = match serde_json::from_str(&allowed_parents_json) {
        Ok(types) => types,
        Err(e) => {
            return Err(ProblemDetails::new(
                "https://example.com/probs/internal-error".to_string(),
                "Internal Error".to_string(),
                StatusCode::INTERNAL_SERVER_ERROR,
                format!("Failed to parse allowed_parent_types JSON: {}", e),
            ));
        }
    };
    // fdd-end fdd-resource-group-feature-group-management-algo-validate-type-compatibility:ph-2:inst-parse-allowed-parents

    // fdd-begin fdd-resource-group-feature-group-management-algo-validate-type-compatibility:ph-2:inst-check-parent-in-list
    if allowed_parent_types.contains(&parent_type_code.to_string()) {
        // fdd-begin fdd-resource-group-feature-group-management-algo-validate-type-compatibility:ph-2:inst-return-compatible
        return Ok(true);
        // fdd-end fdd-resource-group-feature-group-management-algo-validate-type-compatibility:ph-2:inst-return-compatible
    }
    // fdd-end fdd-resource-group-feature-group-management-algo-validate-type-compatibility:ph-2:inst-check-parent-in-list

    // fdd-begin fdd-resource-group-feature-group-management-algo-validate-type-compatibility:ph-2:inst-not-compatible
    // fdd-begin fdd-resource-group-feature-group-management-algo-validate-type-compatibility:ph-2:inst-return-incompatible
    Ok(false)
    // fdd-end fdd-resource-group-feature-group-management-algo-validate-type-compatibility:ph-2:inst-return-incompatible
    // fdd-end fdd-resource-group-feature-group-management-algo-validate-type-compatibility:ph-2:inst-not-compatible
}
// fdd-end fdd-resource-group-feature-group-management-algo-validate-type-compatibility:ph-2:inst-db-get-allowed-parents

/// Check hierarchy depth constraint
// @fdd-algo:fdd-resource-group-feature-group-management-algo-check-depth:ph-3
pub async fn check_hierarchy_depth(
    db: &SqlitePool,
    parent_id: Option<&str>,
    max_depth: u32,
) -> Result<bool, ProblemDetails> {
    // fdd-begin fdd-resource-group-feature-group-management-algo-check-depth:ph-3:inst-check-root
    if parent_id.is_none() {
        // fdd-begin fdd-resource-group-feature-group-management-algo-check-depth:ph-3:inst-return-root-ok
        return Ok(true);
        // fdd-end fdd-resource-group-feature-group-management-algo-check-depth:ph-3:inst-return-root-ok
    }
    // fdd-end fdd-resource-group-feature-group-management-algo-check-depth:ph-3:inst-check-root

    // fdd-begin fdd-resource-group-feature-group-management-algo-check-depth:ph-3:inst-not-root
    // fdd-begin fdd-resource-group-feature-group-management-algo-check-depth:ph-3:inst-db-get-max-depth
    let parent_id_str = match parent_id {
        Some(id) => id,
        None => {
            // This should never happen due to check above, but handle explicitly for clarity
            return Err(ProblemDetails::new(
                "https://example.com/probs/internal-error".to_string(),
                "Internal Error".to_string(),
                StatusCode::INTERNAL_SERVER_ERROR,
                "Parent ID is None when checking depth".to_string(),
            ));
        }
    };
    let current_depth = match sqlx::query_scalar::<_, Option<i64>>(
        "SELECT MAX(depth) FROM closure_table WHERE descendant_id = ?",
    )
    .bind(parent_id_str)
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
    };
    // fdd-end fdd-resource-group-feature-group-management-algo-check-depth:ph-3:inst-db-get-max-depth

    // fdd-begin fdd-resource-group-feature-group-management-algo-check-depth:ph-3:inst-calculate-new-depth
    let new_depth = current_depth + 1;
    // fdd-end fdd-resource-group-feature-group-management-algo-check-depth:ph-3:inst-calculate-new-depth

    // fdd-begin fdd-resource-group-feature-group-management-algo-check-depth:ph-3:inst-check-depth-violation
    if new_depth > max_depth {
        // fdd-begin fdd-resource-group-feature-group-management-algo-check-depth:ph-3:inst-return-depth-violated
        return Ok(false);
        // fdd-end fdd-resource-group-feature-group-management-algo-check-depth:ph-3:inst-return-depth-violated
    }
    // fdd-end fdd-resource-group-feature-group-management-algo-check-depth:ph-3:inst-check-depth-violation

    // fdd-begin fdd-resource-group-feature-group-management-algo-check-depth:ph-3:inst-depth-ok
    // fdd-begin fdd-resource-group-feature-group-management-algo-check-depth:ph-3:inst-return-depth-ok
    Ok(true)
    // fdd-end fdd-resource-group-feature-group-management-algo-check-depth:ph-3:inst-return-depth-ok
    // fdd-end fdd-resource-group-feature-group-management-algo-check-depth:ph-3:inst-depth-ok
    // fdd-end fdd-resource-group-feature-group-management-algo-check-depth:ph-3:inst-not-root
}

/// Check hierarchy width constraint
// @fdd-algo:fdd-resource-group-feature-group-management-algo-check-width:ph-3
pub async fn check_hierarchy_width(
    db: &SqlitePool,
    parent_id: Option<&str>,
    max_width: Option<u32>,
) -> Result<bool, ProblemDetails> {
    // fdd-begin fdd-resource-group-feature-group-management-algo-check-width:ph-3:inst-check-width-configured
    if max_width.is_none() {
        // fdd-begin fdd-resource-group-feature-group-management-algo-check-width:ph-3:inst-return-no-constraint
        return Ok(true);
        // fdd-end fdd-resource-group-feature-group-management-algo-check-width:ph-3:inst-return-no-constraint
    }
    // fdd-end fdd-resource-group-feature-group-management-algo-check-width:ph-3:inst-check-width-configured

    // fdd-begin fdd-resource-group-feature-group-management-algo-check-width:ph-3:inst-width-configured
    let max_w = match max_width {
        Some(w) => w,
        None => {
            // This should never happen due to check above, but handle explicitly for clarity
            return Err(ProblemDetails::new(
                "https://example.com/probs/internal-error".to_string(),
                "Internal Error".to_string(),
                StatusCode::INTERNAL_SERVER_ERROR,
                "Max width is None when checking width constraint".to_string(),
            ));
        }
    };
    // fdd-begin fdd-resource-group-feature-group-management-algo-check-width:ph-3:inst-check-root
    if parent_id.is_none() {
        // fdd-begin fdd-resource-group-feature-group-management-algo-check-width:ph-3:inst-db-count-root-groups
        let root_count = match sqlx::query_scalar::<_, i64>(
            "SELECT COUNT(*) FROM resource_groups WHERE parent_id IS NULL",
        )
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
        // fdd-end fdd-resource-group-feature-group-management-algo-check-width:ph-3:inst-db-count-root-groups

        // fdd-begin fdd-resource-group-feature-group-management-algo-check-width:ph-3:inst-calculate-new-width
        let new_width = root_count + 1;
        // fdd-end fdd-resource-group-feature-group-management-algo-check-width:ph-3:inst-calculate-new-width

        // fdd-begin fdd-resource-group-feature-group-management-algo-check-width:ph-3:inst-check-width-violation
        if new_width > max_w {
            // fdd-begin fdd-resource-group-feature-group-management-algo-check-width:ph-3:inst-return-width-violated
            return Ok(false);
            // fdd-end fdd-resource-group-feature-group-management-algo-check-width:ph-3:inst-return-width-violated
        }
        // fdd-end fdd-resource-group-feature-group-management-algo-check-width:ph-3:inst-check-width-violation

        // fdd-begin fdd-resource-group-feature-group-management-algo-check-width:ph-3:inst-width-ok
        // fdd-begin fdd-resource-group-feature-group-management-algo-check-width:ph-3:inst-return-width-ok
        return Ok(true);
        // fdd-end fdd-resource-group-feature-group-management-algo-check-width:ph-3:inst-return-width-ok
        // fdd-end fdd-resource-group-feature-group-management-algo-check-width:ph-3:inst-width-ok
    }
    // fdd-end fdd-resource-group-feature-group-management-algo-check-width:ph-3:inst-check-root

    // fdd-begin fdd-resource-group-feature-group-management-algo-check-width:ph-3:inst-not-root
    // fdd-begin fdd-resource-group-feature-group-management-algo-check-width:ph-3:inst-db-count-children
    let parent_id_str = match parent_id {
        Some(id) => id,
        None => {
            // This should never happen due to check above, but handle explicitly for clarity
            return Err(ProblemDetails::new(
                "https://example.com/probs/internal-error".to_string(),
                "Internal Error".to_string(),
                StatusCode::INTERNAL_SERVER_ERROR,
                "Parent ID is None when checking width".to_string(),
            ));
        }
    };
    let child_count = match sqlx::query_scalar::<_, i64>(
        "SELECT COUNT(*) FROM resource_groups WHERE parent_id = ?",
    )
    .bind(parent_id_str)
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
    // fdd-end fdd-resource-group-feature-group-management-algo-check-width:ph-3:inst-db-count-children

    // fdd-begin fdd-resource-group-feature-group-management-algo-check-width:ph-3:inst-calculate-new-width
    let new_width = child_count + 1;
    // fdd-end fdd-resource-group-feature-group-management-algo-check-width:ph-3:inst-calculate-new-width

    // fdd-begin fdd-resource-group-feature-group-management-algo-check-width:ph-3:inst-check-width-violation
    if new_width > max_w {
        // fdd-begin fdd-resource-group-feature-group-management-algo-check-width:ph-3:inst-return-width-violated
        return Ok(false);
        // fdd-end fdd-resource-group-feature-group-management-algo-check-width:ph-3:inst-return-width-violated
    }
    // fdd-end fdd-resource-group-feature-group-management-algo-check-width:ph-3:inst-check-width-violation

    // fdd-begin fdd-resource-group-feature-group-management-algo-check-width:ph-3:inst-width-ok
    // fdd-begin fdd-resource-group-feature-group-management-algo-check-width:ph-3:inst-return-width-ok
    Ok(true)
    // fdd-end fdd-resource-group-feature-group-management-algo-check-width:ph-3:inst-return-width-ok
    // fdd-end fdd-resource-group-feature-group-management-algo-check-width:ph-3:inst-width-ok
    // fdd-end fdd-resource-group-feature-group-management-algo-check-width:ph-3:inst-not-root
    // fdd-end fdd-resource-group-feature-group-management-algo-check-width:ph-3:inst-width-configured
}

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

    // fdd-begin fdd-resource-group-feature-group-management-algo-detect-cycle:ph-3:inst-no-cycle
    // fdd-begin fdd-resource-group-feature-group-management-algo-detect-cycle:ph-3:inst-return-no-cycle
    Ok(false)
    // fdd-end fdd-resource-group-feature-group-management-algo-detect-cycle:ph-3:inst-return-no-cycle
    // fdd-end fdd-resource-group-feature-group-management-algo-detect-cycle:ph-3:inst-no-cycle
}
// fdd-end fdd-resource-group-feature-group-management-algo-detect-cycle:ph-3:inst-db-get-descendants

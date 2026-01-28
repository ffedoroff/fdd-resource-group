use axum::{
    extract::{Path, Query, State},
    http::{header, StatusCode},
    response::IntoResponse,
    Json,
};
use serde::Deserialize;
use sqlx::SqlitePool;
use uuid::Uuid;

use crate::api::extractors::ApplicationId;
use crate::domain::ResourceGroup;
use crate::error::{AppError, ProblemDetails};
use crate::groups::{CreateGroupRequest, GroupResponse, UpdateGroupRequest, HierarchyGroupResponse};
use crate::groups::{MoveGroupRequest, validation::{check_hierarchy_depth, check_hierarchy_width, validate_type_compatibility, detect_cycle}};
use crate::references::validation::check_group_has_references;
use crate::utils::parse_rfc3339_timestamp;
use std::collections::HashMap;

// Type alias for complex descendant record tuple
type DescendantRecord = (String, String, String, Option<String>, Option<String>, String, String, i64);

/// Create a new resource group.
///
/// # Request
///
/// Accepts a JSON body with:
/// - `type_code`: Type code (required, must exist)
/// - `name`: Group name (required)
/// - `external_id`: Optional external identifier
/// - `parent_id`: Optional parent group ID
///
/// # Response
///
/// Returns `201 Created` with the created group data and `Location` header on success.
/// Returns `400 Bad Request` with RFC-9457 Problem Details for validation errors.
///
/// # Errors
///
/// - `400 Bad Request`: Invalid type code, invalid parent-child type relationship, hierarchy depth/width constraint violation
/// - `404 Not Found`: Type or parent group not found
/// - `401 Unauthorized`: Missing or invalid bearer token
/// - `500 Internal Server Error`: Database errors
// @fdd-flow:fdd-resource-group-feature-group-management-flow-create-group:ph-1
// @fdd-req:fdd-resource-group-feature-group-management-req-create-group:ph-1
// fdd-begin fdd-resource-group-feature-group-management-flow-create-group:ph-1:inst-receive-request
// fdd-begin fdd-resource-group-feature-group-management-req-create-type:ph-1:inst-extract-body
// fdd-begin fdd-resource-group-feature-group-management-flow-create-group:ph-1:inst-extract-body
pub async fn create_group(
    State(db): State<SqlitePool>,
    ApplicationId(_application_id): ApplicationId,
    Json(body): Json<CreateGroupRequest>,
) -> impl IntoResponse {
    // Authentication handled by ApplicationId extractor (ph-2:inst-authenticate)

    // fdd-begin fdd-resource-group-feature-group-management-flow-create-group:ph-2:inst-db-validate-type-exists
    // fdd-begin fdd-resource-group-feature-group-management-flow-create-group:ph-2:inst-check-type-exists
    let type_exists = sqlx::query_scalar::<_, bool>(
        "SELECT EXISTS(SELECT 1 FROM resource_group_types WHERE code = ?)",
    )
    .bind(&body.type_code)
    .fetch_one(&db)
    .await;

    match type_exists {
        Ok(true) => {
            // Type exists, continue
        }
        Ok(false) => {
            // fdd-begin fdd-resource-group-feature-group-management-flow-create-group:ph-3:inst-return-type-not-found
            return ProblemDetails::new(
                "https://example.com/probs/validation-error".to_string(),
                "Validation Error".to_string(),
                StatusCode::BAD_REQUEST,
                format!("Type not found: {}", body.type_code),
            )
            .with_instance("/groups".to_string())
            .into_response();
            // fdd-end fdd-resource-group-feature-group-management-flow-create-group:ph-3:inst-return-type-not-found
        }
        Err(e) => {
            return AppError::InternalError(format!("Database error: {}", e)).into_response();
        }
    }
    // fdd-end fdd-resource-group-feature-group-management-flow-create-group:ph-2:inst-check-type-exists
    // fdd-end fdd-resource-group-feature-group-management-flow-create-group:ph-2:inst-db-validate-type-exists

    // fdd-begin fdd-resource-group-feature-group-management-flow-create-group:ph-2:inst-check-parent-provided
    if let Some(parent_id) = &body.parent_id {
        // fdd-begin fdd-resource-group-feature-group-management-flow-create-group:ph-1:inst-db-select-parent
        // fdd-begin fdd-resource-group-feature-group-management-flow-create-group:ph-1:inst-check-parent-exists
        let parent_record = match sqlx::query_as::<_, (String, String, String, Option<String>, Option<String>, String, String)>(
            "SELECT id, type_code, name, external_id, parent_id, strftime('%Y-%m-%dT%H:%M:%SZ', created_at) as created_at, strftime('%Y-%m-%dT%H:%M:%SZ', updated_at) as updated_at FROM resource_groups WHERE id = ?",
        )
        .bind(parent_id)
        .fetch_optional(&db)
        .await
        {
            Ok(Some(record)) => record,
            Ok(None) => {
                return ProblemDetails::new(
                    "https://example.com/probs/not-found".to_string(),
                    "Not Found".to_string(),
                    StatusCode::NOT_FOUND,
                    format!("Parent group not found: {}", parent_id),
                )
                .with_instance("/groups".to_string())
                .into_response();
            }
            Err(e) => {
                return AppError::InternalError(format!("Database error: {}", e)).into_response();
            }
        };
        // fdd-end fdd-resource-group-feature-group-management-flow-create-group:ph-1:inst-check-parent-exists
        // fdd-end fdd-resource-group-feature-group-management-flow-create-group:ph-1:inst-db-select-parent

        let parent_type_code = parent_record.1;

        // fdd-begin fdd-resource-group-feature-group-management-flow-create-group:ph-2:inst-check-type-compatibility
        // fdd-begin fdd-resource-group-feature-group-management-flow-create-group:ph-2:inst-db-get-allowed-parents
        match validate_type_compatibility(&db, &body.type_code, &parent_type_code).await {
            Ok(true) => {
                // Types compatible, continue
            }
            Ok(false) => {
                // fdd-begin fdd-resource-group-feature-group-management-flow-create-group:ph-3:inst-return-type-incompatible
                return ProblemDetails::new(
                    "https://example.com/probs/validation-error".to_string(),
                    "Validation Error".to_string(),
                    StatusCode::BAD_REQUEST,
                    format!("Type {} cannot have parent of type {}", body.type_code, parent_type_code),
                )
                .with_instance("/groups".to_string())
                .into_response();
                // fdd-end fdd-resource-group-feature-group-management-flow-create-group:ph-3:inst-return-type-incompatible
            }
            Err(e) => {
                return e.into_response() as axum::response::Response;
            }
        }
        // fdd-end fdd-resource-group-feature-group-management-flow-create-group:ph-2:inst-db-get-allowed-parents
        // fdd-end fdd-resource-group-feature-group-management-flow-create-group:ph-2:inst-check-type-compatibility

        // fdd-begin fdd-resource-group-feature-group-management-flow-create-group:ph-3:inst-check-depth
        // fdd-begin fdd-resource-group-feature-group-management-flow-create-group:ph-3:inst-check-depth-result
        const MAX_DEPTH: u32 = 10; // Default max depth
        match check_hierarchy_depth(&db, Some(parent_id), MAX_DEPTH).await {
            Ok(true) => {
                // Depth OK, continue
            }
            Ok(false) => {
                // fdd-begin fdd-resource-group-feature-group-management-flow-create-group:ph-3:inst-return-depth-error
                return ProblemDetails::new(
                    "https://example.com/probs/validation-error".to_string(),
                    "Validation Error".to_string(),
                    StatusCode::BAD_REQUEST,
                    format!("Hierarchy depth constraint violated: max_depth={}", MAX_DEPTH),
                )
                .with_instance("/groups".to_string())
                .into_response();
                // fdd-end fdd-resource-group-feature-group-management-flow-create-group:ph-3:inst-return-depth-error
            }
            Err(e) => {
                return e.into_response() as axum::response::Response;
            }
        }
        // fdd-end fdd-resource-group-feature-group-management-flow-create-group:ph-3:inst-check-depth-result
        // fdd-end fdd-resource-group-feature-group-management-flow-create-group:ph-3:inst-check-depth

        // fdd-begin fdd-resource-group-feature-group-management-flow-create-group:ph-3:inst-check-width
        // fdd-begin fdd-resource-group-feature-group-management-flow-create-group:ph-3:inst-check-width-result
        // Width constraint is optional - checking with None (no max width configured)
        match check_hierarchy_width(&db, Some(parent_id), None).await {
            Ok(true) => {
                // Width OK, continue
            }
            Ok(false) => {
                // fdd-begin fdd-resource-group-feature-group-management-flow-create-group:ph-3:inst-return-width-error
                return ProblemDetails::new(
                    "https://example.com/probs/validation-error".to_string(),
                    "Validation Error".to_string(),
                    StatusCode::BAD_REQUEST,
                    "Hierarchy width constraint violated".to_string(),
                )
                .with_instance("/groups".to_string())
                .into_response();
                // fdd-end fdd-resource-group-feature-group-management-flow-create-group:ph-3:inst-return-width-error
            }
            Err(e) => {
                return e.into_response() as axum::response::Response;
            }
        }
        // fdd-end fdd-resource-group-feature-group-management-flow-create-group:ph-3:inst-check-width-result
        // fdd-end fdd-resource-group-feature-group-management-flow-create-group:ph-3:inst-check-width
    } else {
        // Root group (no parent) - skip validation checks
    }
    // fdd-end fdd-resource-group-feature-group-management-flow-create-group:ph-2:inst-check-parent-provided

    // fdd-begin fdd-resource-group-feature-group-management-flow-create-group:ph-1:inst-generate-id
    // fdd-begin fdd-resource-group-feature-group-management-flow-create-group:ph-1:inst-generate-id-root
    let group_id = Uuid::new_v4().to_string();
    // fdd-end fdd-resource-group-feature-group-management-flow-create-group:ph-1:inst-generate-id-root
    // fdd-end fdd-resource-group-feature-group-management-flow-create-group:ph-1:inst-generate-id

    // fdd-begin fdd-resource-group-feature-group-management-flow-create-group:ph-1:inst-begin-transaction
    // fdd-begin fdd-resource-group-feature-group-management-flow-create-group:ph-1:inst-begin-transaction-root
    let mut tx = match db.begin().await {
        Ok(tx) => tx,
        Err(e) => {
            return AppError::InternalError(format!("Failed to begin transaction: {}", e))
                .into_response();
        }
    };
    // fdd-end fdd-resource-group-feature-group-management-flow-create-group:ph-1:inst-begin-transaction-root
    // fdd-end fdd-resource-group-feature-group-management-flow-create-group:ph-1:inst-begin-transaction

    // fdd-begin fdd-resource-group-feature-group-management-flow-create-group:ph-1:inst-db-insert-group
    // fdd-begin fdd-resource-group-feature-group-management-flow-create-group:ph-1:inst-db-insert-root
    if let Err(e) = sqlx::query(
        "INSERT INTO resource_groups (id, type_code, name, external_id, parent_id, created_at, updated_at) VALUES (?, ?, ?, ?, ?, CURRENT_TIMESTAMP, CURRENT_TIMESTAMP)",
    )
    .bind(&group_id)
    .bind(&body.type_code)
    .bind(&body.name)
    .bind(&body.external_id)
    .bind(&body.parent_id)
    .execute(&mut *tx)
    .await
    {
        let _ = tx.rollback().await;
        return AppError::InternalError(format!("Database error: {}", e)).into_response();
    }
    // fdd-end fdd-resource-group-feature-group-management-flow-create-group:ph-1:inst-db-insert-root
    // fdd-end fdd-resource-group-feature-group-management-flow-create-group:ph-1:inst-db-insert-group

    // @fdd-algo:fdd-resource-group-feature-group-management-algo-update-closure-table:ph-4
    // fdd-begin fdd-resource-group-feature-group-management-flow-create-group:ph-4:inst-update-closure
    // fdd-begin fdd-resource-group-feature-group-management-algo-update-closure-table:ph-4:inst-insert-self-ref
    // Insert self-reference
    if let Err(e) = sqlx::query(
        "INSERT INTO closure_table (ancestor_id, descendant_id, depth) VALUES (?, ?, 0)",
    )
    .bind(&group_id)
    .bind(&group_id)
    .execute(&mut *tx)
    .await
    {
        let _ = tx.rollback().await;
        return AppError::InternalError(format!("Failed to update closure table: {}", e))
            .into_response();
    }
    // fdd-end fdd-resource-group-feature-group-management-algo-update-closure-table:ph-4:inst-insert-self-ref

    // fdd-begin fdd-resource-group-feature-group-management-algo-update-closure-table:ph-4:inst-check-parent-provided
    // If parent exists, add parent paths
    if let Some(parent_id) = &body.parent_id {
        // fdd-begin fdd-resource-group-feature-group-management-algo-update-closure-table:ph-4:inst-db-get-parent-ancestors
        // fdd-begin fdd-resource-group-feature-group-management-algo-update-closure-table:ph-4:inst-for-each-ancestor
        // fdd-begin fdd-resource-group-feature-group-management-algo-update-closure-table:ph-4:inst-insert-ancestor-path
        // Insert paths from all parent ancestors (excluding self-reference to avoid duplicate with direct parent)
        // This includes the parent itself (from its self-reference) and all its ancestors
        if let Err(e) = sqlx::query(
            "INSERT INTO closure_table (ancestor_id, descendant_id, depth)
             SELECT ancestor_id, ?, depth + 1
             FROM closure_table
             WHERE descendant_id = ?",
        )
        .bind(&group_id)
        .bind(parent_id)
        .execute(&mut *tx)
        .await
        {
            let _ = tx.rollback().await;
            return AppError::InternalError(format!("Failed to update closure table: {}", e))
                .into_response();
        }
        // fdd-end fdd-resource-group-feature-group-management-algo-update-closure-table:ph-4:inst-insert-ancestor-path
        // fdd-end fdd-resource-group-feature-group-management-algo-update-closure-table:ph-4:inst-for-each-ancestor
        // fdd-end fdd-resource-group-feature-group-management-algo-update-closure-table:ph-4:inst-db-get-parent-ancestors

        // Note: Direct parent path (parent_id -> group_id, depth=1) is already inserted above
        // from the parent's self-reference (parent_id -> parent_id, depth=0) + 1 = depth=1
        // So we don't need to insert it again here
    } else {
        // Root group - only self-reference inserted (already done above)
    }
    // fdd-end fdd-resource-group-feature-group-management-algo-update-closure-table:ph-4:inst-check-parent-provided
    // fdd-end fdd-resource-group-feature-group-management-flow-create-group:ph-4:inst-update-closure

    // fdd-begin fdd-resource-group-feature-group-management-flow-create-group:ph-1:inst-commit-transaction
    // fdd-begin fdd-resource-group-feature-group-management-flow-create-group:ph-1:inst-commit-transaction-root
    if let Err(e) = tx.commit().await {
        return AppError::InternalError(format!("Failed to commit transaction: {}", e))
            .into_response();
    }
    // fdd-end fdd-resource-group-feature-group-management-flow-create-group:ph-1:inst-commit-transaction-root
    // fdd-end fdd-resource-group-feature-group-management-flow-create-group:ph-1:inst-commit-transaction

    // fdd-begin fdd-resource-group-feature-group-management-flow-create-group:ph-1:inst-db-select-created
    // fdd-begin fdd-resource-group-feature-group-management-flow-create-group:ph-1:inst-db-select-created-root
    let group_record = match sqlx::query_as::<_, (String, String, String, Option<String>, Option<String>, String, String)>(
        "SELECT id, type_code, name, external_id, parent_id, strftime('%Y-%m-%dT%H:%M:%SZ', created_at) as created_at, strftime('%Y-%m-%dT%H:%M:%SZ', updated_at) as updated_at FROM resource_groups WHERE id = ?",
    )
    .bind(&group_id)
    .fetch_one(&db)
    .await
    {
        Ok(record) => record,
        Err(e) => {
            return AppError::InternalError(format!("Database error: {}", e)).into_response();
        }
    };
    // fdd-end fdd-resource-group-feature-group-management-flow-create-group:ph-1:inst-db-select-created-root

    let group = ResourceGroup {
        id: group_record.0,
        type_code: group_record.1,
        name: group_record.2,
        external_id: group_record.3,
        parent_id: group_record.4,
        created_at: match parse_rfc3339_timestamp(&group_record.5) {
            Ok(dt) => dt,
            Err(e) => return (*e).into_response(),
        },
        updated_at: match parse_rfc3339_timestamp(&group_record.6) {
            Ok(dt) => dt,
            Err(e) => return (*e).into_response(),
        },
    };
    // fdd-end fdd-resource-group-feature-group-management-flow-create-group:ph-1:inst-db-select-created

    // fdd-begin fdd-resource-group-feature-group-management-flow-create-group:ph-1:inst-return-created
    // fdd-begin fdd-resource-group-feature-group-management-flow-create-group:ph-1:inst-return-created-root
    let response = GroupResponse::from(group);
    (
        StatusCode::CREATED,
        [(
            header::LOCATION,
            format!("/groups/{}", response.id),
        )],
        Json(response),
    )
        .into_response()
    // fdd-end fdd-resource-group-feature-group-management-flow-create-group:ph-1:inst-return-created-root
    // fdd-end fdd-resource-group-feature-group-management-flow-create-group:ph-1:inst-return-created
    // fdd-end fdd-resource-group-feature-group-management-flow-create-group:ph-1:inst-extract-body
    // fdd-end fdd-resource-group-feature-group-management-req-create-type:ph-1:inst-extract-body
    // fdd-end fdd-resource-group-feature-group-management-flow-create-group:ph-1:inst-receive-request
}

/// Get a resource group by ID.
///
/// # Parameters
///
/// - `id`: Group ID (path parameter, UUID)
///
/// # Response
///
/// Returns `200 OK` with group data on success.
/// Returns `404 Not Found` if group does not exist.
///
/// # Errors
///
/// - `404 Not Found`: Group ID does not exist
/// - `401 Unauthorized`: Missing or invalid bearer token
/// - `500 Internal Server Error`: Database errors
// @fdd-flow:fdd-resource-group-feature-group-management-flow-get-group:ph-1
// @fdd-req:fdd-resource-group-feature-group-management-req-get-group:ph-1
// fdd-begin fdd-resource-group-feature-group-management-flow-get-group:ph-1:inst-receive-request
pub async fn get_group(
    State(db): State<SqlitePool>,
    ApplicationId(_application_id): ApplicationId,
    Path(id): Path<String>,
) -> impl IntoResponse {
    // Authentication handled by ApplicationId extractor (ph-2:inst-authenticate)
    // Path extractor handles ID extraction (ph-1:inst-extract-id)
    // fdd-begin fdd-resource-group-feature-group-management-flow-get-group:ph-1:inst-db-select-group
    // fdd-begin fdd-resource-group-feature-group-management-flow-get-group:ph-1:inst-check-found
    let group_record = match sqlx::query_as::<_, (String, String, String, Option<String>, Option<String>, String, String)>(
        "SELECT id, type_code, name, external_id, parent_id, strftime('%Y-%m-%dT%H:%M:%SZ', created_at) as created_at, strftime('%Y-%m-%dT%H:%M:%SZ', updated_at) as updated_at FROM resource_groups WHERE id = ?",
    )
    .bind(&id)
    .fetch_optional(&db)
    .await
    {
        Ok(Some(record)) => {
            // fdd-begin fdd-resource-group-feature-group-management-flow-get-group:ph-1:inst-group-found
            record
            // fdd-end fdd-resource-group-feature-group-management-flow-get-group:ph-1:inst-group-found
        }
        Ok(None) => {
            // fdd-begin fdd-resource-group-feature-group-management-flow-get-group:ph-3:inst-return-not-found
            return ProblemDetails::new(
                "https://example.com/probs/not-found".to_string(),
                "Not Found".to_string(),
                StatusCode::NOT_FOUND,
                format!("Group not found: {}", id),
            )
            .with_instance(format!("/groups/{}", id))
            .into_response();
            // fdd-end fdd-resource-group-feature-group-management-flow-get-group:ph-3:inst-return-not-found
        }
        Err(e) => {
            return AppError::InternalError(format!("Database error: {}", e)).into_response();
        }
    };
    // fdd-end fdd-resource-group-feature-group-management-flow-get-group:ph-1:inst-check-found
    // fdd-end fdd-resource-group-feature-group-management-flow-get-group:ph-1:inst-db-select-group

    // fdd-begin fdd-resource-group-feature-group-management-flow-get-group:ph-1:inst-group-found
    let group = ResourceGroup {
        id: group_record.0,
        type_code: group_record.1,
        name: group_record.2,
        external_id: group_record.3,
        parent_id: group_record.4,
        created_at: match parse_rfc3339_timestamp(&group_record.5) {
            Ok(dt) => dt,
            Err(e) => return (*e).into_response(),
        },
        updated_at: match parse_rfc3339_timestamp(&group_record.6) {
            Ok(dt) => dt,
            Err(e) => return (*e).into_response(),
        },
    };
    // fdd-end fdd-resource-group-feature-group-management-flow-get-group:ph-1:inst-group-found

    // fdd-begin fdd-resource-group-feature-group-management-flow-get-group:ph-1:inst-return-type
    (StatusCode::OK, Json(GroupResponse::from(group))).into_response()
    // fdd-end fdd-resource-group-feature-group-management-flow-get-group:ph-1:inst-return-type
    // fdd-end fdd-resource-group-feature-group-management-flow-get-group:ph-1:inst-receive-request
}

/// Update a resource group.
///
/// # Parameters
///
/// - `id`: Group ID (path parameter, UUID)
///
/// # Request
///
/// Accepts a JSON body with:
/// - `name`: Optional new group name
/// - `external_id`: Optional new external identifier
///
/// # Response
///
/// Returns `200 OK` with updated group data on success.
/// Returns `404 Not Found` if group does not exist.
///
/// # Errors
///
/// - `404 Not Found`: Group ID does not exist
/// - `401 Unauthorized`: Missing or invalid bearer token
/// - `500 Internal Server Error`: Database errors
// @fdd-flow:fdd-resource-group-feature-group-management-flow-update-group:ph-1
// @fdd-req:fdd-resource-group-feature-group-management-req-update-group:ph-1
// fdd-begin fdd-resource-group-feature-group-management-flow-update-group:ph-1:inst-receive-request
// fdd-begin fdd-resource-group-feature-group-management-flow-update-group:ph-1:inst-extract-params
pub async fn update_group(
    State(db): State<SqlitePool>,
    ApplicationId(_application_id): ApplicationId,
    Path(id): Path<String>,
    Json(body): Json<UpdateGroupRequest>,
) -> impl IntoResponse {
    // Authentication handled by ApplicationId extractor

    // fdd-begin fdd-resource-group-feature-group-management-flow-update-group:ph-1:inst-db-select-type
    let group_exists = match sqlx::query_scalar::<_, bool>(
        "SELECT EXISTS(SELECT 1 FROM resource_groups WHERE id = ?)",
    )
    .bind(&id)
    .fetch_one(&db)
    .await
    {
        Ok(exists) => exists,
        Err(e) => {
            return AppError::InternalError(format!("Database error: {}", e)).into_response();
        }
    };

    if !group_exists {
        return ProblemDetails::new(
            "https://example.com/probs/not-found".to_string(),
            "Not Found".to_string(),
            StatusCode::NOT_FOUND,
            format!("Group not found: {}", id),
        )
        .with_instance(format!("/groups/{}", id))
        .into_response();
    }
    // fdd-end fdd-resource-group-feature-group-management-flow-update-group:ph-1:inst-db-select-type

    // fdd-begin fdd-resource-group-feature-group-management-flow-update-group:ph-1:inst-check-parent-in-body
    if body.parent_id.is_some() {
        // fdd-begin fdd-resource-group-feature-group-management-flow-update-group:ph-3:inst-return-parent-change-error
        return ProblemDetails::new(
            "https://example.com/probs/validation-error".to_string(),
            "Validation Error".to_string(),
            StatusCode::BAD_REQUEST,
            "Parent changes require POST /groups/{id}/move endpoint".to_string(),
        )
        .with_instance(format!("/groups/{}", id))
        .into_response();
        // fdd-end fdd-resource-group-feature-group-management-flow-update-group:ph-3:inst-return-parent-change-error
    }
    // fdd-end fdd-resource-group-feature-group-management-flow-update-group:ph-1:inst-check-parent-in-body

    // fdd-begin fdd-resource-group-feature-group-management-flow-update-group:ph-1:inst-no-parent-change

    // fdd-begin fdd-resource-group-feature-group-management-flow-update-group:ph-1:inst-db-update-group
    if let Err(e) = sqlx::query(
        "UPDATE resource_groups SET name = COALESCE(?, name), external_id = COALESCE(?, external_id), updated_at = CURRENT_TIMESTAMP WHERE id = ?",
    )
    .bind(&body.name)
    .bind(&body.external_id)
    .bind(&id)
    .execute(&db)
    .await
    {
        return AppError::InternalError(format!("Database error: {}", e)).into_response();
    }
    // fdd-end fdd-resource-group-feature-group-management-flow-update-group:ph-1:inst-db-update-group

    // fdd-begin fdd-resource-group-feature-group-management-flow-update-group:ph-1:inst-db-select-updated
    let group_record = match sqlx::query_as::<_, (String, String, String, Option<String>, Option<String>, String, String)>(
        "SELECT id, type_code, name, external_id, parent_id, strftime('%Y-%m-%dT%H:%M:%SZ', created_at) as created_at, strftime('%Y-%m-%dT%H:%M:%SZ', updated_at) as updated_at FROM resource_groups WHERE id = ?",
    )
    .bind(&id)
    .fetch_one(&db)
    .await
    {
        Ok(record) => record,
        Err(e) => {
            return AppError::InternalError(format!("Database error: {}", e)).into_response();
        }
    };

    let group = ResourceGroup {
        id: group_record.0,
        type_code: group_record.1,
        name: group_record.2,
        external_id: group_record.3,
        parent_id: group_record.4,
        created_at: match parse_rfc3339_timestamp(&group_record.5) {
            Ok(dt) => dt,
            Err(e) => return (*e).into_response(),
        },
        updated_at: match parse_rfc3339_timestamp(&group_record.6) {
            Ok(dt) => dt,
            Err(e) => return (*e).into_response(),
        },
    };
    // fdd-end fdd-resource-group-feature-group-management-flow-update-group:ph-1:inst-db-select-updated

    // fdd-begin fdd-resource-group-feature-group-management-flow-update-group:ph-1:inst-return-updated
    (StatusCode::OK, Json(GroupResponse::from(group))).into_response()
    // fdd-end fdd-resource-group-feature-group-management-flow-update-group:ph-1:inst-return-updated
    // fdd-end fdd-resource-group-feature-group-management-flow-update-group:ph-1:inst-no-parent-change
    // fdd-end fdd-resource-group-feature-group-management-flow-update-group:ph-1:inst-extract-params
    // fdd-end fdd-resource-group-feature-group-management-flow-update-group:ph-1:inst-receive-request
}

/// Delete a resource group.
///
/// # Parameters
///
/// - `id`: Group ID (path parameter, UUID)
///
/// # Response
///
/// Returns `204 No Content` on successful deletion.
/// Returns `404 Not Found` if group does not exist.
/// Returns `409 Conflict` if group has children or active references.
///
/// # Errors
///
/// - `404 Not Found`: Group ID does not exist
/// - `409 Conflict`: Group has children or active references
/// - `401 Unauthorized`: Missing or invalid bearer token
/// - `500 Internal Server Error`: Database errors
// @fdd-flow:fdd-resource-group-feature-group-management-flow-delete-group:ph-1
// @fdd-req:fdd-resource-group-feature-group-management-req-delete-group:ph-1
// fdd-begin fdd-resource-group-feature-group-management-flow-delete-group:ph-1:inst-receive-request
pub async fn delete_group(
    State(db): State<SqlitePool>,
    ApplicationId(_application_id): ApplicationId,
    Path(id): Path<String>,
) -> impl IntoResponse {
    // Authentication handled by ApplicationId extractor (ph-2:inst-authenticate)
    // Path extractor handles ID extraction (ph-1:inst-extract-id)
    // fdd-begin fdd-resource-group-feature-group-management-flow-delete-group:ph-1:inst-db-select-group
    // fdd-begin fdd-resource-group-feature-group-management-flow-delete-group:ph-1:inst-check-found
    let group_exists = match sqlx::query_scalar::<_, bool>(
        "SELECT EXISTS(SELECT 1 FROM resource_groups WHERE id = ?)",
    )
    .bind(&id)
    .fetch_one(&db)
    .await
    {
        Ok(exists) => exists,
        Err(e) => {
            return AppError::InternalError(format!("Database error: {}", e)).into_response();
        }
    };

    if !group_exists {
        // fdd-begin fdd-resource-group-feature-group-management-flow-delete-group:ph-3:inst-return-not-found
        return ProblemDetails::new(
            "https://example.com/probs/not-found".to_string(),
            "Not Found".to_string(),
            StatusCode::NOT_FOUND,
            format!("Group not found: {}", id),
        )
        .with_instance(format!("/groups/{}", id))
        .into_response();
        // fdd-end fdd-resource-group-feature-group-management-flow-delete-group:ph-3:inst-return-not-found
    }
    // fdd-end fdd-resource-group-feature-group-management-flow-delete-group:ph-1:inst-check-found
    // fdd-end fdd-resource-group-feature-group-management-flow-delete-group:ph-1:inst-db-select-group
    // Group found, continue (ph-1:inst-group-found)

    // fdd-begin fdd-resource-group-feature-group-management-flow-delete-group:ph-1:inst-db-check-children
    // fdd-begin fdd-resource-group-feature-group-management-flow-delete-group:ph-1:inst-check-children-exist
    let child_count = match sqlx::query_scalar::<_, i64>(
        "SELECT COUNT(*) FROM resource_groups WHERE parent_id = ?",
    )
    .bind(&id)
    .fetch_one(&db)
    .await
    {
        Ok(count) => count,
        Err(e) => {
            return AppError::InternalError(format!("Database error: {}", e)).into_response();
        }
    };

    if child_count > 0 {
        // fdd-begin fdd-resource-group-feature-group-management-flow-delete-group:ph-3:inst-return-children-error
        return ProblemDetails::new(
            "https://example.com/probs/group-has-children".to_string(),
            "Conflict".to_string(),
            StatusCode::CONFLICT,
            "Cannot delete group: has child groups".to_string(),
        )
        .with_instance(format!("/groups/{}", id))
        .into_response();
        // fdd-end fdd-resource-group-feature-group-management-flow-delete-group:ph-3:inst-return-children-error
    }
    // fdd-end fdd-resource-group-feature-group-management-flow-delete-group:ph-1:inst-check-children-exist
    // fdd-end fdd-resource-group-feature-group-management-flow-delete-group:ph-1:inst-db-check-children
    // No children, continue (ph-1:inst-no-children)

    // fdd-begin fdd-resource-group-feature-group-management-flow-delete-group:ph-1:inst-db-check-references
    // fdd-begin fdd-resource-group-feature-reference-management-flow-check-references-before-deletion:ph-2:inst-db-count-references
    // fdd-begin fdd-resource-group-feature-reference-management-flow-check-references-before-deletion:ph-2:inst-check-references-exist
    match check_group_has_references(&db, &id).await {
        Ok(true) => {
            // fdd-begin fdd-resource-group-feature-group-management-flow-delete-group:ph-1:inst-check-references-exist
            // fdd-begin fdd-resource-group-feature-group-management-flow-delete-group:ph-3:inst-return-references-error
            // fdd-begin fdd-resource-group-feature-reference-management-flow-check-references-before-deletion:ph-2:inst-return-has-references
            return ProblemDetails::new(
                "https://example.com/probs/group-has-references".to_string(),
                "Conflict".to_string(),
                StatusCode::CONFLICT,
                "Cannot delete group: has active references".to_string(),
            )
            .with_instance(format!("/groups/{}", id))
            .into_response();
            // fdd-end fdd-resource-group-feature-reference-management-flow-check-references-before-deletion:ph-2:inst-return-has-references
            // fdd-end fdd-resource-group-feature-group-management-flow-delete-group:ph-3:inst-return-references-error
            // fdd-end fdd-resource-group-feature-group-management-flow-delete-group:ph-1:inst-check-references-exist
        }
        Ok(false) => {
            // No references, continue (ph-1:inst-no-references)
        }
        Err(e) => {
            return AppError::InternalError(format!("Database error checking references: {}", e)).into_response();
        }
    }
    // fdd-end fdd-resource-group-feature-reference-management-flow-check-references-before-deletion:ph-2:inst-check-references-exist
    // fdd-end fdd-resource-group-feature-reference-management-flow-check-references-before-deletion:ph-2:inst-db-count-references
    // fdd-end fdd-resource-group-feature-group-management-flow-delete-group:ph-1:inst-db-check-references

    // fdd-begin fdd-resource-group-feature-group-management-flow-delete-group:ph-1:inst-begin-transaction
    let mut tx = match db.begin().await {
        Ok(tx) => tx,
        Err(e) => {
            return AppError::InternalError(format!("Failed to begin transaction: {}", e))
                .into_response();
        }
    };
    // fdd-end fdd-resource-group-feature-group-management-flow-delete-group:ph-1:inst-begin-transaction

    // fdd-begin fdd-resource-group-feature-group-management-flow-delete-group:ph-4:inst-db-delete-closure
    if let Err(e) = sqlx::query(
        "DELETE FROM closure_table WHERE ancestor_id = ? OR descendant_id = ?",
    )
    .bind(&id)
    .bind(&id)
    .execute(&mut *tx)
    .await
    {
        let _ = tx.rollback().await;
        return AppError::InternalError(format!("Failed to delete closure table entries: {}", e))
            .into_response();
    }
    // fdd-end fdd-resource-group-feature-group-management-flow-delete-group:ph-4:inst-db-delete-closure

    // fdd-begin fdd-resource-group-feature-group-management-flow-delete-group:ph-1:inst-db-delete-group
    if let Err(e) = sqlx::query("DELETE FROM resource_groups WHERE id = ?")
        .bind(&id)
        .execute(&mut *tx)
        .await
    {
        let _ = tx.rollback().await;
        return AppError::InternalError(format!("Database error: {}", e)).into_response();
    }
    // fdd-end fdd-resource-group-feature-group-management-flow-delete-group:ph-1:inst-db-delete-group

    // fdd-begin fdd-resource-group-feature-group-management-flow-delete-group:ph-1:inst-commit-transaction
    if let Err(e) = tx.commit().await {
        return AppError::InternalError(format!("Failed to commit transaction: {}", e))
            .into_response();
    }
    // fdd-end fdd-resource-group-feature-group-management-flow-delete-group:ph-1:inst-commit-transaction

    // fdd-begin fdd-resource-group-feature-group-management-flow-delete-group:ph-1:inst-return-deleted
    StatusCode::NO_CONTENT.into_response()
    // fdd-end fdd-resource-group-feature-group-management-flow-delete-group:ph-1:inst-return-deleted
    // fdd-end fdd-resource-group-feature-group-management-flow-delete-group:ph-1:inst-receive-request
}

/// Move a resource group subtree to a new parent.
///
/// # Parameters
///
/// - `id`: Group ID to move (path parameter, UUID)
///
/// # Request
///
/// Accepts a JSON body with:
/// - `new_parent_id`: Optional new parent group ID (None to make root)
///
/// # Response
///
/// Returns `200 OK` on successful move.
/// Returns `400 Bad Request` if move would create a cycle or violate type compatibility.
///
/// # Errors
///
/// - `400 Bad Request`: Cycle detected, invalid type compatibility, hierarchy constraint violation
/// - `404 Not Found`: Group or new parent not found
/// - `401 Unauthorized`: Missing or invalid bearer token
/// - `500 Internal Server Error`: Database errors
// @fdd-flow:fdd-resource-group-feature-group-management-flow-move-subtree:ph-1
// @fdd-req:fdd-resource-group-feature-group-management-req-move-subtree:ph-1
// fdd-begin fdd-resource-group-feature-group-management-flow-move-subtree:ph-1:inst-extract-params
pub async fn move_group(
    State(db): State<SqlitePool>,
    ApplicationId(_application_id): ApplicationId,
    Path(id): Path<String>,
    Json(body): Json<MoveGroupRequest>,
) -> impl IntoResponse {
    // Authentication handled by ApplicationId extractor

    // fdd-begin fdd-resource-group-feature-group-management-flow-move-subtree:ph-1:inst-db-select-group
    let group_record = match sqlx::query_as::<_, (String, String, String, Option<String>, Option<String>, String, String)>(
        "SELECT id, type_code, name, external_id, parent_id, strftime('%Y-%m-%dT%H:%M:%SZ', created_at) as created_at, strftime('%Y-%m-%dT%H:%M:%SZ', updated_at) as updated_at FROM resource_groups WHERE id = ?",
    )
    .bind(&id)
    .fetch_optional(&db)
    .await
    {
        Ok(Some(record)) => record,
        Ok(None) => {
            return ProblemDetails::new(
                "https://example.com/probs/not-found".to_string(),
                "Not Found".to_string(),
                StatusCode::NOT_FOUND,
                format!("Group not found: {}", id),
            )
            .with_instance(format!("/groups/{}", id))
            .into_response();
        }
        Err(e) => {
            return AppError::InternalError(format!("Database error: {}", e)).into_response();
        }
    };
    // fdd-end fdd-resource-group-feature-group-management-flow-move-subtree:ph-1:inst-db-select-group

    let group_type_code = group_record.1.clone();

    // fdd-begin fdd-resource-group-feature-group-management-flow-move-subtree:ph-1:inst-check-new-parent-provided
    if let Some(new_parent_id) = &body.new_parent_id {
        // fdd-begin fdd-resource-group-feature-group-management-flow-move-subtree:ph-1:inst-db-select-new-parent
        let new_parent_record = match sqlx::query_as::<_, (String, String, String, Option<String>, Option<String>, String, String)>(
            "SELECT id, type_code, name, external_id, parent_id, strftime('%Y-%m-%dT%H:%M:%SZ', created_at) as created_at, strftime('%Y-%m-%dT%H:%M:%SZ', updated_at) as updated_at FROM resource_groups WHERE id = ?",
        )
        .bind(new_parent_id)
        .fetch_optional(&db)
        .await
        {
            Ok(Some(record)) => record,
            Ok(None) => {
                return ProblemDetails::new(
                    "https://example.com/probs/not-found".to_string(),
                    "Not Found".to_string(),
                    StatusCode::NOT_FOUND,
                    format!("New parent group not found: {}", new_parent_id),
                )
                .with_instance(format!("/groups/{}", id))
                .into_response();
            }
            Err(e) => {
                return AppError::InternalError(format!("Database error: {}", e)).into_response();
            }
        };
        // fdd-end fdd-resource-group-feature-group-management-flow-move-subtree:ph-1:inst-db-select-new-parent

        let new_parent_type_code = new_parent_record.1;

        // fdd-begin fdd-resource-group-feature-group-management-flow-move-subtree:ph-3:inst-check-cycle
        // fdd-begin fdd-resource-group-feature-group-management-flow-move-subtree:ph-3:inst-check-cycle-result
        match detect_cycle(&db, &id, new_parent_id).await {
            Ok(true) => {
                // fdd-begin fdd-resource-group-feature-group-management-flow-move-subtree:ph-3:inst-return-cycle-error
                return ProblemDetails::new(
                    "https://example.com/probs/cycle-detected".to_string(),
                    "Cycle Detected".to_string(),
                    StatusCode::BAD_REQUEST,
                    "Cannot move group: new parent is a descendant, would create cycle".to_string(),
                )
                .with_instance(format!("/groups/{}", id))
                .into_response();
                // fdd-end fdd-resource-group-feature-group-management-flow-move-subtree:ph-3:inst-return-cycle-error
            }
            Ok(false) => {
                // No cycle detected, continue
            }
            Err(e) => {
                return e.into_response() as axum::response::Response;
            }
        }
        // fdd-end fdd-resource-group-feature-group-management-flow-move-subtree:ph-3:inst-check-cycle-result
        // fdd-end fdd-resource-group-feature-group-management-flow-move-subtree:ph-3:inst-check-cycle

        // fdd-begin fdd-resource-group-feature-group-management-flow-move-subtree:ph-2:inst-check-type-compatibility
        match validate_type_compatibility(&db, &group_type_code, &new_parent_type_code).await {
            Ok(true) => {}
            Ok(false) => {
                return ProblemDetails::new(
                    "https://example.com/probs/validation-error".to_string(),
                    "Validation Error".to_string(),
                    StatusCode::BAD_REQUEST,
                    format!("Type {} cannot have parent of type {}", group_type_code, new_parent_type_code),
                )
                .with_instance(format!("/groups/{}", id))
                .into_response();
            }
            Err(e) => {
                return e.into_response() as axum::response::Response;
            }
        }
        // fdd-end fdd-resource-group-feature-group-management-flow-move-subtree:ph-2:inst-check-type-compatibility

        // fdd-begin fdd-resource-group-feature-group-management-flow-move-subtree:ph-3:inst-check-depth
        // fdd-begin fdd-resource-group-feature-group-management-flow-move-subtree:ph-3:inst-check-depth-result
        const MAX_DEPTH: u32 = 10;
        match check_hierarchy_depth(&db, Some(new_parent_id), MAX_DEPTH).await {
            Ok(true) => {
                // Depth OK, continue
            }
            Ok(false) => {
                // fdd-begin fdd-resource-group-feature-group-management-flow-move-subtree:ph-3:inst-return-depth-error
                return ProblemDetails::new(
                    "https://example.com/probs/validation-error".to_string(),
                    "Validation Error".to_string(),
                    StatusCode::BAD_REQUEST,
                    format!("Hierarchy depth constraint violated: max_depth={}", MAX_DEPTH),
                )
                .with_instance(format!("/groups/{}", id))
                .into_response();
                // fdd-end fdd-resource-group-feature-group-management-flow-move-subtree:ph-3:inst-return-depth-error
            }
            Err(e) => {
                return e.into_response() as axum::response::Response;
            }
        }
        // fdd-end fdd-resource-group-feature-group-management-flow-move-subtree:ph-3:inst-check-depth-result
        // fdd-end fdd-resource-group-feature-group-management-flow-move-subtree:ph-3:inst-check-depth

        // fdd-begin fdd-resource-group-feature-group-management-flow-move-subtree:ph-3:inst-check-width
        // fdd-begin fdd-resource-group-feature-group-management-flow-move-subtree:ph-3:inst-check-width-result
        // Width constraint is optional - checking with None (no max width configured)
        match check_hierarchy_width(&db, Some(new_parent_id), None).await {
            Ok(true) => {
                // Width OK, continue
            }
            Ok(false) => {
                // fdd-begin fdd-resource-group-feature-group-management-flow-move-subtree:ph-3:inst-return-width-error
                return ProblemDetails::new(
                    "https://example.com/probs/validation-error".to_string(),
                    "Validation Error".to_string(),
                    StatusCode::BAD_REQUEST,
                    "Hierarchy width constraint violated".to_string(),
                )
                .with_instance(format!("/groups/{}", id))
                .into_response();
                // fdd-end fdd-resource-group-feature-group-management-flow-move-subtree:ph-3:inst-return-width-error
            }
            Err(e) => {
                return e.into_response() as axum::response::Response;
            }
        }
        // fdd-end fdd-resource-group-feature-group-management-flow-move-subtree:ph-3:inst-check-width-result
        // fdd-end fdd-resource-group-feature-group-management-flow-move-subtree:ph-3:inst-check-width

        // fdd-begin fdd-resource-group-feature-group-management-flow-move-subtree:ph-1:inst-begin-transaction
        let mut tx = match db.begin().await {
            Ok(tx) => tx,
            Err(e) => {
                return AppError::InternalError(format!("Failed to begin transaction: {}", e))
                    .into_response();
            }
        };
        // fdd-end fdd-resource-group-feature-group-management-flow-move-subtree:ph-1:inst-begin-transaction

        // fdd-begin fdd-resource-group-feature-group-management-flow-move-subtree:ph-1:inst-db-update-parent
        if let Err(e) = sqlx::query(
            "UPDATE resource_groups SET parent_id = ?, updated_at = CURRENT_TIMESTAMP WHERE id = ?",
        )
        .bind(new_parent_id)
        .bind(&id)
        .execute(&mut *tx)
        .await
        {
            let _ = tx.rollback().await;
            return AppError::InternalError(format!("Database error: {}", e)).into_response();
        }
        // fdd-end fdd-resource-group-feature-group-management-flow-move-subtree:ph-1:inst-db-update-parent

        // fdd-begin fdd-resource-group-feature-group-management-flow-move-subtree:ph-4:inst-rebuild-closure
        // Rebuild closure table for subtree
        if let Err(e) = rebuild_closure_subtree(&mut tx, &id).await {
            let _ = tx.rollback().await;
            return AppError::InternalError(format!("Failed to rebuild closure table: {}", e))
                .into_response();
        }
        // fdd-end fdd-resource-group-feature-group-management-flow-move-subtree:ph-4:inst-rebuild-closure

        // fdd-begin fdd-resource-group-feature-group-management-flow-move-subtree:ph-1:inst-commit-transaction
        if let Err(e) = tx.commit().await {
            return AppError::InternalError(format!("Failed to commit transaction: {}", e))
                .into_response();
        }
        // fdd-end fdd-resource-group-feature-group-management-flow-move-subtree:ph-1:inst-commit-transaction

        // fdd-begin fdd-resource-group-feature-group-management-flow-move-subtree:ph-1:inst-return-success
        StatusCode::OK.into_response()
        // fdd-end fdd-resource-group-feature-group-management-flow-move-subtree:ph-1:inst-return-success
    } else {
        // fdd-begin fdd-resource-group-feature-group-management-flow-move-subtree:ph-1:inst-move-to-root
        // Move to root (parent_id = NULL)
        let mut tx = match db.begin().await {
            Ok(tx) => tx,
            Err(e) => {
                return AppError::InternalError(format!("Failed to begin transaction: {}", e))
                    .into_response();
            }
        };

        if let Err(e) = sqlx::query(
            "UPDATE resource_groups SET parent_id = NULL, updated_at = CURRENT_TIMESTAMP WHERE id = ?",
        )
        .bind(&id)
        .execute(&mut *tx)
        .await
        {
            let _ = tx.rollback().await;
            return AppError::InternalError(format!("Database error: {}", e)).into_response();
        }

        if let Err(e) = rebuild_closure_subtree(&mut tx, &id).await {
            let _ = tx.rollback().await;
            return AppError::InternalError(format!("Failed to rebuild closure table: {}", e))
                .into_response();
        }

        if let Err(e) = tx.commit().await {
            return AppError::InternalError(format!("Failed to commit transaction: {}", e))
                .into_response();
        }

        StatusCode::OK.into_response()
        // fdd-end fdd-resource-group-feature-group-management-flow-move-subtree:ph-1:inst-move-to-root
    }
    // fdd-end fdd-resource-group-feature-group-management-flow-move-subtree:ph-1:inst-check-new-parent-provided
}
// fdd-end fdd-resource-group-feature-group-management-flow-move-subtree:ph-1:inst-extract-params

/// Rebuild closure table for a subtree
// @fdd-algo:fdd-resource-group-feature-group-management-algo-rebuild-closure-subtree:ph-4
// fdd-begin fdd-resource-group-feature-group-management-algo-rebuild-closure-subtree:ph-4:inst-db-get-subtree-ids
async fn rebuild_closure_subtree(
    tx: &mut sqlx::Transaction<'_, sqlx::Sqlite>,
    group_id: &str,
) -> Result<(), sqlx::Error> {
    // Get all groups in subtree first (before deleting closure entries)
    let subtree_ids: Vec<String> = sqlx::query_scalar::<_, String>(
        "SELECT id FROM resource_groups WHERE id = ? OR id IN (SELECT descendant_id FROM closure_table WHERE ancestor_id = ? AND depth > 0)",
    )
    .bind(group_id)
    .bind(group_id)
    .fetch_all(&mut **tx)
    .await?;
    // fdd-end fdd-resource-group-feature-group-management-algo-rebuild-closure-subtree:ph-4:inst-db-get-subtree-ids

    // fdd-begin fdd-resource-group-feature-group-management-algo-rebuild-closure-subtree:ph-4:inst-delete-old-paths
    // Delete old paths for subtree (using the IDs we collected)
    for subtree_id in &subtree_ids {
        sqlx::query(
            "DELETE FROM closure_table WHERE descendant_id = ?",
        )
        .bind(subtree_id)
        .execute(&mut **tx)
        .await?;
    }
    // fdd-end fdd-resource-group-feature-group-management-algo-rebuild-closure-subtree:ph-4:inst-delete-old-paths

    // fdd-begin fdd-resource-group-feature-group-management-algo-rebuild-closure-subtree:ph-4:inst-for-each-subtree-group
    // Rebuild closure table for each group in subtree
    for subtree_group_id in subtree_ids {
        // fdd-begin fdd-resource-group-feature-group-management-algo-rebuild-closure-subtree:ph-4:inst-insert-self-ref
        // Insert self-reference
        sqlx::query(
            "INSERT INTO closure_table (ancestor_id, descendant_id, depth) VALUES (?, ?, 0)",
        )
        .bind(&subtree_group_id)
        .bind(&subtree_group_id)
        .execute(&mut **tx)
        .await?;
        // fdd-end fdd-resource-group-feature-group-management-algo-rebuild-closure-subtree:ph-4:inst-insert-self-ref

        // fdd-begin fdd-resource-group-feature-group-management-algo-rebuild-closure-subtree:ph-4:inst-db-get-parent
        // Get parent
        let parent_id: Option<String> = sqlx::query_scalar::<_, Option<String>>(
            "SELECT parent_id FROM resource_groups WHERE id = ?",
        )
        .bind(&subtree_group_id)
        .fetch_one(&mut **tx)
        .await?;
        // fdd-end fdd-resource-group-feature-group-management-algo-rebuild-closure-subtree:ph-4:inst-db-get-parent

        // fdd-begin fdd-resource-group-feature-group-management-algo-rebuild-closure-subtree:ph-4:inst-check-has-parent
        if let Some(pid) = parent_id {
            // fdd-begin fdd-resource-group-feature-group-management-algo-rebuild-closure-subtree:ph-4:inst-db-get-parent-ancestors
            // Get parent's ancestors (includes parent's self-reference and all its ancestors)
            let parent_ancestors: Vec<(String, i64)> = sqlx::query_as::<_, (String, i64)>(
                "SELECT ancestor_id, depth FROM closure_table WHERE descendant_id = ?",
            )
            .bind(&pid)
            .fetch_all(&mut **tx)
            .await?;
            // fdd-end fdd-resource-group-feature-group-management-algo-rebuild-closure-subtree:ph-4:inst-db-get-parent-ancestors

            // fdd-begin fdd-resource-group-feature-group-management-algo-rebuild-closure-subtree:ph-4:inst-for-each-ancestor
            // Insert paths from all ancestors to this group
            // Note: This includes the parent itself (from its self-reference: parent_id -> parent_id, depth=0)
            // which becomes (parent_id -> subtree_group_id, depth=1), so we don't need to insert it separately
            for (ancestor_id, ancestor_depth) in parent_ancestors {
                // fdd-begin fdd-resource-group-feature-group-management-algo-rebuild-closure-subtree:ph-4:inst-calculate-relative-depth
                let relative_depth = ancestor_depth + 1;
                // fdd-end fdd-resource-group-feature-group-management-algo-rebuild-closure-subtree:ph-4:inst-calculate-relative-depth
                // fdd-begin fdd-resource-group-feature-group-management-algo-rebuild-closure-subtree:ph-4:inst-insert-ancestor-path
                sqlx::query(
                    "INSERT INTO closure_table (ancestor_id, descendant_id, depth) VALUES (?, ?, ?)",
                )
                .bind(&ancestor_id)
                .bind(&subtree_group_id)
                .bind(relative_depth)
                .execute(&mut **tx)
                .await?;
                // fdd-end fdd-resource-group-feature-group-management-algo-rebuild-closure-subtree:ph-4:inst-insert-ancestor-path
            }
            // fdd-end fdd-resource-group-feature-group-management-algo-rebuild-closure-subtree:ph-4:inst-for-each-ancestor

            // Note: Direct parent path (parent_id -> subtree_group_id, depth=1) is already inserted above
            // from the parent's self-reference (parent_id -> parent_id, depth=0) + 1 = depth=1
            // So we don't need to insert it again here
        }
        // fdd-end fdd-resource-group-feature-group-management-algo-rebuild-closure-subtree:ph-4:inst-check-has-parent
    }
    // fdd-end fdd-resource-group-feature-group-management-algo-rebuild-closure-subtree:ph-4:inst-for-each-subtree-group

    Ok(())
}

/// Query parameters for ancestors endpoint
#[derive(Debug, Deserialize)]
pub struct AncestorsQuery {
    #[serde(default)]
    pub max_depth: Option<i64>,
}

/// Query parameters for descendants endpoint
#[derive(Debug, Deserialize)]
pub struct DescendantsQuery {
    #[serde(default)]
    pub max_depth: Option<i64>,
    #[serde(default)]
    pub max_width: Option<i64>,
}

/// Query ancestors of a resource group.
///
/// # Parameters
///
/// - `id`: Group ID (path parameter, UUID)
/// - `max_depth`: Optional query parameter to limit ancestor depth
///
/// # Response
///
/// Returns `200 OK` with an array of ancestor groups ordered by depth (closest first).
/// Returns `404 Not Found` if group does not exist.
///
/// # Errors
///
/// - `404 Not Found`: Group ID does not exist
/// - `400 Bad Request`: Invalid max_depth parameter
/// - `401 Unauthorized`: Missing or invalid bearer token
/// - `500 Internal Server Error`: Database errors
// @fdd-flow:fdd-resource-group-feature-hierarchy-queries-flow-query-ancestors:ph-1
// fdd-begin fdd-resource-group-feature-hierarchy-queries-flow-query-ancestors:ph-1:inst-receive-request
// fdd-begin fdd-resource-group-feature-hierarchy-queries-flow-query-ancestors:ph-1:inst-construct-ancestors-request
pub async fn query_ancestors(
    State(db): State<SqlitePool>,
    ApplicationId(_application_id): ApplicationId,
    Path(id): Path<String>,
    Query(params): Query<AncestorsQuery>,
) -> impl IntoResponse {
    // Authentication handled by ApplicationId extractor
    // Path and Query extractors handle parameter extraction

    // fdd-begin fdd-resource-group-feature-hierarchy-queries-flow-query-ancestors:ph-1:inst-db-select-group
    // fdd-begin fdd-resource-group-feature-hierarchy-queries-flow-query-ancestors:ph-1:inst-check-found
    let group_exists = match sqlx::query_scalar::<_, bool>(
        "SELECT EXISTS(SELECT 1 FROM resource_groups WHERE id = ?)",
    )
    .bind(&id)
    .fetch_one(&db)
    .await
    {
        Ok(exists) => exists,
        Err(e) => {
            return AppError::InternalError(format!("Database error: {}", e)).into_response();
        }
    };

    if !group_exists {
        // fdd-begin fdd-resource-group-feature-hierarchy-queries-flow-query-ancestors:ph-3:inst-return-not-found
        return ProblemDetails::new(
            "https://example.com/probs/not-found".to_string(),
            "Not Found".to_string(),
            StatusCode::NOT_FOUND,
            format!("Group not found: {}", id),
        )
        .with_instance(format!("/groups/{}/ancestors", id))
        .into_response();
        // fdd-end fdd-resource-group-feature-hierarchy-queries-flow-query-ancestors:ph-3:inst-return-not-found
    }
    // fdd-end fdd-resource-group-feature-hierarchy-queries-flow-query-ancestors:ph-1:inst-check-found
    // fdd-end fdd-resource-group-feature-hierarchy-queries-flow-query-ancestors:ph-1:inst-db-select-group

    // fdd-begin fdd-resource-group-feature-hierarchy-queries-flow-query-ancestors:ph-1:inst-group-found
    // fdd-begin fdd-resource-group-feature-hierarchy-queries-flow-query-ancestors:ph-3:inst-check-max-depth
    // fdd-begin fdd-resource-group-feature-hierarchy-queries-flow-query-ancestors:ph-3:inst-validate-max-depth
    if let Some(max_depth) = params.max_depth {
        if max_depth <= 0 {
            // fdd-begin fdd-resource-group-feature-hierarchy-queries-flow-query-ancestors:ph-3:inst-check-max-depth-valid
            // fdd-begin fdd-resource-group-feature-hierarchy-queries-flow-query-ancestors:ph-3:inst-return-max-depth-error
            return ProblemDetails::new(
                "https://example.com/probs/validation-error".to_string(),
                "Validation Error".to_string(),
                StatusCode::BAD_REQUEST,
                "max_depth must be a positive integer".to_string(),
            )
            .with_instance(format!("/groups/{}/ancestors", id))
            .into_response();
            // fdd-end fdd-resource-group-feature-hierarchy-queries-flow-query-ancestors:ph-3:inst-return-max-depth-error
            // fdd-end fdd-resource-group-feature-hierarchy-queries-flow-query-ancestors:ph-3:inst-check-max-depth-valid
        }
    }
    // fdd-end fdd-resource-group-feature-hierarchy-queries-flow-query-ancestors:ph-3:inst-validate-max-depth
    // fdd-end fdd-resource-group-feature-hierarchy-queries-flow-query-ancestors:ph-3:inst-check-max-depth

    // fdd-begin fdd-resource-group-feature-hierarchy-queries-flow-query-ancestors:ph-3:inst-max-depth-valid
    // fdd-begin fdd-resource-group-feature-hierarchy-queries-flow-query-ancestors:ph-1:inst-db-query-ancestors-with-depth
    // fdd-begin fdd-resource-group-feature-hierarchy-queries-flow-query-ancestors:ph-1:inst-db-query-ancestors
    let ancestors = if let Some(max_depth) = params.max_depth {
        // fdd-begin fdd-resource-group-feature-hierarchy-queries-algo-apply-depth-constraint:ph-3:inst-check-max-depth-provided
        // fdd-begin fdd-resource-group-feature-hierarchy-queries-algo-apply-depth-constraint:ph-3:inst-add-depth-filter
        match sqlx::query_as::<_, (String, String, String, Option<String>, Option<String>, String, String, i64)>(
            "SELECT g.id, g.type_code, g.name, g.external_id, g.parent_id, g.created_at, g.updated_at, ct.depth 
             FROM resource_groups g 
             JOIN closure_table ct ON g.id = ct.ancestor_id 
             WHERE ct.descendant_id = ? AND ct.depth > 0 AND ct.depth <= ? 
             ORDER BY ct.depth ASC",
        )
        .bind(&id)
        .bind(max_depth)
        .fetch_all(&db)
        .await
        {
            Ok(records) => records,
            Err(e) => {
                return AppError::InternalError(format!("Database error: {}", e)).into_response();
            }
        }
        // fdd-end fdd-resource-group-feature-hierarchy-queries-algo-apply-depth-constraint:ph-3:inst-add-depth-filter
        // fdd-end fdd-resource-group-feature-hierarchy-queries-algo-apply-depth-constraint:ph-3:inst-check-max-depth-provided
    } else {
        // fdd-begin fdd-resource-group-feature-hierarchy-queries-flow-query-ancestors:ph-3:inst-no-max-depth
        // fdd-begin fdd-resource-group-feature-hierarchy-queries-algo-apply-depth-constraint:ph-3:inst-no-depth-constraint
        // fdd-begin fdd-resource-group-feature-hierarchy-queries-algo-apply-depth-constraint:ph-3:inst-skip-depth-filter
        match sqlx::query_as::<_, (String, String, String, Option<String>, Option<String>, String, String, i64)>(
            "SELECT g.id, g.type_code, g.name, g.external_id, g.parent_id, g.created_at, g.updated_at, ct.depth 
             FROM resource_groups g 
             JOIN closure_table ct ON g.id = ct.ancestor_id 
             WHERE ct.descendant_id = ? AND ct.depth > 0 
             ORDER BY ct.depth ASC",
        )
        .bind(&id)
        .fetch_all(&db)
        .await
        {
            Ok(records) => records,
            Err(e) => {
                return AppError::InternalError(format!("Database error: {}", e)).into_response();
            }
        }
        // fdd-end fdd-resource-group-feature-hierarchy-queries-algo-apply-depth-constraint:ph-3:inst-skip-depth-filter
        // fdd-end fdd-resource-group-feature-hierarchy-queries-algo-apply-depth-constraint:ph-3:inst-no-depth-constraint
        // fdd-end fdd-resource-group-feature-hierarchy-queries-flow-query-ancestors:ph-3:inst-no-max-depth
    };
    // fdd-end fdd-resource-group-feature-hierarchy-queries-flow-query-ancestors:ph-1:inst-db-query-ancestors
    // fdd-end fdd-resource-group-feature-hierarchy-queries-flow-query-ancestors:ph-1:inst-db-query-ancestors-with-depth

    // fdd-begin fdd-resource-group-feature-hierarchy-queries-flow-query-ancestors:ph-1:inst-return-ancestors
    let response: Vec<HierarchyGroupResponse> = ancestors
        .into_iter()
        .map(|(id, type_code, name, external_id, parent_id, created_at, updated_at, depth)| {
            HierarchyGroupResponse {
                id,
                type_code,
                name,
                external_id,
                parent_id,
                created_at,
                updated_at,
                depth,
            }
        })
        .collect();

    (StatusCode::OK, Json(response)).into_response()
    // fdd-end fdd-resource-group-feature-hierarchy-queries-flow-query-ancestors:ph-1:inst-return-ancestors
    // fdd-end fdd-resource-group-feature-hierarchy-queries-flow-query-ancestors:ph-3:inst-max-depth-valid
    // fdd-end fdd-resource-group-feature-hierarchy-queries-flow-query-ancestors:ph-1:inst-group-found
    // fdd-end fdd-resource-group-feature-hierarchy-queries-flow-query-ancestors:ph-1:inst-construct-ancestors-request
    // fdd-end fdd-resource-group-feature-hierarchy-queries-flow-query-ancestors:ph-1:inst-receive-request
}

/// Query descendants of a resource group.
///
/// # Parameters
///
/// - `id`: Group ID (path parameter, UUID)
/// - `max_depth`: Optional query parameter to limit descendant depth
/// - `max_width`: Optional query parameter to limit width at each level
///
/// # Response
///
/// Returns `200 OK` with an array of descendant groups ordered by depth and name.
/// Returns `404 Not Found` if group does not exist.
///
/// # Errors
///
/// - `404 Not Found`: Group ID does not exist
/// - `400 Bad Request`: Invalid max_depth or max_width parameter
/// - `401 Unauthorized`: Missing or invalid bearer token
/// - `500 Internal Server Error`: Database errors
// @fdd-flow:fdd-resource-group-feature-hierarchy-queries-flow-query-descendants:ph-1
// fdd-begin fdd-resource-group-feature-hierarchy-queries-flow-query-descendants:ph-1:inst-receive-request
// fdd-begin fdd-resource-group-feature-hierarchy-queries-flow-query-descendants:ph-2:inst-construct-descendants-request
pub async fn query_descendants(
    State(db): State<SqlitePool>,
    ApplicationId(_application_id): ApplicationId,
    Path(id): Path<String>,
    Query(params): Query<DescendantsQuery>,
) -> impl IntoResponse {
    // Authentication handled by ApplicationId extractor
    // Path and Query extractors handle parameter extraction

    // fdd-begin fdd-resource-group-feature-hierarchy-queries-flow-query-descendants:ph-2:inst-db-select-group
    // fdd-begin fdd-resource-group-feature-hierarchy-queries-flow-query-descendants:ph-2:inst-check-found
    let group_exists = match sqlx::query_scalar::<_, bool>(
        "SELECT EXISTS(SELECT 1 FROM resource_groups WHERE id = ?)",
    )
    .bind(&id)
    .fetch_one(&db)
    .await
    {
        Ok(exists) => exists,
        Err(e) => {
            return AppError::InternalError(format!("Database error: {}", e)).into_response();
        }
    };

    if !group_exists {
        // fdd-begin fdd-resource-group-feature-hierarchy-queries-flow-query-descendants:ph-3:inst-return-not-found
        return ProblemDetails::new(
            "https://example.com/probs/not-found".to_string(),
            "Not Found".to_string(),
            StatusCode::NOT_FOUND,
            format!("Group not found: {}", id),
        )
        .with_instance(format!("/groups/{}/descendants", id))
        .into_response();
        // fdd-end fdd-resource-group-feature-hierarchy-queries-flow-query-descendants:ph-3:inst-return-not-found
    }
    // fdd-end fdd-resource-group-feature-hierarchy-queries-flow-query-descendants:ph-2:inst-check-found
    // fdd-end fdd-resource-group-feature-hierarchy-queries-flow-query-descendants:ph-2:inst-db-select-group

    // fdd-begin fdd-resource-group-feature-hierarchy-queries-flow-query-descendants:ph-2:inst-group-found
    // fdd-begin fdd-resource-group-feature-hierarchy-queries-flow-query-descendants:ph-3:inst-check-max-depth
    // fdd-begin fdd-resource-group-feature-hierarchy-queries-flow-query-descendants:ph-3:inst-validate-max-depth
    if let Some(max_depth) = params.max_depth {
        if max_depth <= 0 {
            // fdd-begin fdd-resource-group-feature-hierarchy-queries-flow-query-descendants:ph-3:inst-check-max-depth-valid
            // fdd-begin fdd-resource-group-feature-hierarchy-queries-flow-query-descendants:ph-3:inst-return-max-depth-error
            return ProblemDetails::new(
                "https://example.com/probs/validation-error".to_string(),
                "Validation Error".to_string(),
                StatusCode::BAD_REQUEST,
                "max_depth must be a positive integer".to_string(),
            )
            .with_instance(format!("/groups/{}/descendants", id))
            .into_response();
            // fdd-end fdd-resource-group-feature-hierarchy-queries-flow-query-descendants:ph-3:inst-return-max-depth-error
            // fdd-end fdd-resource-group-feature-hierarchy-queries-flow-query-descendants:ph-3:inst-check-max-depth-valid
        }
    }
    // fdd-end fdd-resource-group-feature-hierarchy-queries-flow-query-descendants:ph-3:inst-validate-max-depth
    // fdd-end fdd-resource-group-feature-hierarchy-queries-flow-query-descendants:ph-3:inst-check-max-depth

    // fdd-begin fdd-resource-group-feature-hierarchy-queries-flow-query-descendants:ph-3:inst-check-max-width
    // fdd-begin fdd-resource-group-feature-hierarchy-queries-flow-query-descendants:ph-3:inst-validate-max-width
    if let Some(max_width) = params.max_width {
        if max_width <= 0 {
            // fdd-begin fdd-resource-group-feature-hierarchy-queries-flow-query-descendants:ph-3:inst-check-max-width-valid
            // fdd-begin fdd-resource-group-feature-hierarchy-queries-flow-query-descendants:ph-3:inst-return-max-width-error
            return ProblemDetails::new(
                "https://example.com/probs/validation-error".to_string(),
                "Validation Error".to_string(),
                StatusCode::BAD_REQUEST,
                "max_width must be a positive integer".to_string(),
            )
            .with_instance(format!("/groups/{}/descendants", id))
            .into_response();
            // fdd-end fdd-resource-group-feature-hierarchy-queries-flow-query-descendants:ph-3:inst-return-max-width-error
            // fdd-end fdd-resource-group-feature-hierarchy-queries-flow-query-descendants:ph-3:inst-check-max-width-valid
        }
    }
    // fdd-end fdd-resource-group-feature-hierarchy-queries-flow-query-descendants:ph-3:inst-validate-max-width
    // fdd-end fdd-resource-group-feature-hierarchy-queries-flow-query-descendants:ph-3:inst-check-max-width

    // fdd-begin fdd-resource-group-feature-hierarchy-queries-flow-query-descendants:ph-2:inst-apply-depth-constraint
    // fdd-begin fdd-resource-group-feature-hierarchy-queries-algo-apply-depth-constraint:ph-3:inst-check-max-depth-provided
    // fdd-begin fdd-resource-group-feature-hierarchy-queries-algo-apply-depth-constraint:ph-3:inst-add-depth-filter
    // Build base query with optional depth constraint
    let descendants = if let Some(max_depth) = params.max_depth {
        match sqlx::query_as::<_, (String, String, String, Option<String>, Option<String>, String, String, i64)>(
            "SELECT g.id, g.type_code, g.name, g.external_id, g.parent_id, g.created_at, g.updated_at, ct.depth 
             FROM resource_groups g 
             JOIN closure_table ct ON g.id = ct.descendant_id 
             WHERE ct.ancestor_id = ? AND ct.depth > 0 AND ct.depth <= ? 
             ORDER BY ct.depth ASC",
        )
        .bind(&id)
        .bind(max_depth)
        .fetch_all(&db)
        .await
        {
            Ok(records) => records,
            Err(e) => {
                return AppError::InternalError(format!("Database error: {}", e)).into_response();
            }
        }
    } else {
        // fdd-begin fdd-resource-group-feature-hierarchy-queries-algo-apply-depth-constraint:ph-3:inst-no-depth-constraint
        // fdd-begin fdd-resource-group-feature-hierarchy-queries-algo-apply-depth-constraint:ph-3:inst-skip-depth-filter
        match sqlx::query_as::<_, (String, String, String, Option<String>, Option<String>, String, String, i64)>(
            "SELECT g.id, g.type_code, g.name, g.external_id, g.parent_id, g.created_at, g.updated_at, ct.depth 
             FROM resource_groups g 
             JOIN closure_table ct ON g.id = ct.descendant_id 
             WHERE ct.ancestor_id = ? AND ct.depth > 0 
             ORDER BY ct.depth ASC",
        )
        .bind(&id)
        .fetch_all(&db)
        .await
        {
            Ok(records) => records,
            Err(e) => {
                return AppError::InternalError(format!("Database error: {}", e)).into_response();
            }
        }
        // fdd-end fdd-resource-group-feature-hierarchy-queries-algo-apply-depth-constraint:ph-3:inst-skip-depth-filter
        // fdd-end fdd-resource-group-feature-hierarchy-queries-algo-apply-depth-constraint:ph-3:inst-no-depth-constraint
    };
    // fdd-end fdd-resource-group-feature-hierarchy-queries-algo-apply-depth-constraint:ph-3:inst-add-depth-filter
    // fdd-end fdd-resource-group-feature-hierarchy-queries-algo-apply-depth-constraint:ph-3:inst-check-max-depth-provided
    // fdd-end fdd-resource-group-feature-hierarchy-queries-flow-query-descendants:ph-2:inst-apply-depth-constraint

    // fdd-begin fdd-resource-group-feature-hierarchy-queries-flow-query-descendants:ph-3:inst-apply-width-constraint
    // fdd-begin fdd-resource-group-feature-hierarchy-queries-algo-apply-width-constraint:ph-3:inst-check-max-width-provided
    let filtered_descendants = if let Some(max_width) = params.max_width {
        // fdd-begin fdd-resource-group-feature-hierarchy-queries-algo-apply-width-constraint:ph-3:inst-width-provided
        // fdd-begin fdd-resource-group-feature-hierarchy-queries-algo-apply-width-constraint:ph-3:inst-group-by-depth
        // Group by depth level
        let mut by_depth: HashMap<i64, Vec<DescendantRecord>> = HashMap::new();
        for record in descendants {
            let depth = record.7;
            by_depth.entry(depth).or_default().push(record);
        }
        // fdd-end fdd-resource-group-feature-hierarchy-queries-algo-apply-width-constraint:ph-3:inst-group-by-depth

        // fdd-begin fdd-resource-group-feature-hierarchy-queries-algo-apply-width-constraint:ph-3:inst-for-each-depth
        let mut result = Vec::new();
        let mut depths: Vec<i64> = by_depth.keys().cloned().collect();
        depths.sort();
        for depth in depths {
            let mut groups_at_depth = match by_depth.remove(&depth) {
                Some(groups) => groups,
                None => {
                    // This should never happen since we collected keys from by_depth
                    // But handle gracefully to avoid panic
                    continue;
                }
            };
            // fdd-begin fdd-resource-group-feature-hierarchy-queries-algo-apply-width-constraint:ph-3:inst-check-width-violation
            if groups_at_depth.len() as i64 > max_width {
                // fdd-begin fdd-resource-group-feature-hierarchy-queries-algo-apply-width-constraint:ph-3:inst-limit-width
                // Sort by id for deterministic ordering, then take first max_width
                groups_at_depth.sort_by(|a, b| a.0.cmp(&b.0));
                groups_at_depth.truncate(max_width as usize);
                // fdd-end fdd-resource-group-feature-hierarchy-queries-algo-apply-width-constraint:ph-3:inst-limit-width
            }
            // fdd-end fdd-resource-group-feature-hierarchy-queries-algo-apply-width-constraint:ph-3:inst-check-width-violation
            result.extend(groups_at_depth);
        }
        // fdd-end fdd-resource-group-feature-hierarchy-queries-algo-apply-width-constraint:ph-3:inst-for-each-depth

        // fdd-begin fdd-resource-group-feature-hierarchy-queries-algo-apply-width-constraint:ph-3:inst-return-filtered
        result
        // fdd-end fdd-resource-group-feature-hierarchy-queries-algo-apply-width-constraint:ph-3:inst-return-filtered
        // fdd-end fdd-resource-group-feature-hierarchy-queries-algo-apply-width-constraint:ph-3:inst-width-provided
    } else {
        // fdd-begin fdd-resource-group-feature-hierarchy-queries-algo-apply-width-constraint:ph-3:inst-return-unfiltered
        descendants
        // fdd-end fdd-resource-group-feature-hierarchy-queries-algo-apply-width-constraint:ph-3:inst-return-unfiltered
    };
    // fdd-end fdd-resource-group-feature-hierarchy-queries-algo-apply-width-constraint:ph-3:inst-check-max-width-provided
    // fdd-end fdd-resource-group-feature-hierarchy-queries-flow-query-descendants:ph-3:inst-apply-width-constraint


    // fdd-begin fdd-resource-group-feature-hierarchy-queries-flow-query-descendants:ph-2:inst-return-descendants
    let response: Vec<HierarchyGroupResponse> = filtered_descendants
        .into_iter()
        .map(|(id, type_code, name, external_id, parent_id, created_at, updated_at, depth)| {
            HierarchyGroupResponse {
                id,
                type_code,
                name,
                external_id,
                parent_id,
                created_at,
                updated_at,
                depth,
            }
        })
        .collect();

    (StatusCode::OK, Json(response)).into_response()
    // fdd-end fdd-resource-group-feature-hierarchy-queries-flow-query-descendants:ph-2:inst-return-descendants
    // fdd-end fdd-resource-group-feature-hierarchy-queries-flow-query-descendants:ph-2:inst-group-found
    // fdd-end fdd-resource-group-feature-hierarchy-queries-flow-query-descendants:ph-2:inst-construct-descendants-request
    // fdd-end fdd-resource-group-feature-hierarchy-queries-flow-query-descendants:ph-1:inst-receive-request
}

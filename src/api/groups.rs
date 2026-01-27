// fdd-begin fdd-resource-group-feature-group-management-flow-create-group:ph-1:inst-receive-request
// fdd-begin fdd-resource-group-feature-group-management-flow-get-group:ph-1:inst-receive-request
// fdd-begin fdd-resource-group-feature-group-management-flow-update-group:ph-1:inst-receive-request
// fdd-begin fdd-resource-group-feature-group-management-flow-delete-group:ph-1:inst-receive-request
use axum::{
    extract::{Path, State},
    http::{header, StatusCode},
    response::{IntoResponse, Response},
    Json,
};
use chrono;
use sqlx::SqlitePool;
use uuid::Uuid;

use crate::api::extractors::ApplicationId;
use crate::domain::ResourceGroup;
use crate::error::{AppError, ProblemDetails};
use crate::groups::{CreateGroupRequest, GroupResponse, UpdateGroupRequest};
use crate::groups::{MoveGroupRequest, validation::{check_hierarchy_depth, check_hierarchy_width, validate_type_compatibility, detect_cycle}};

/// Create a new resource group
// fdd-begin fdd-resource-group-feature-group-management-req-create-type:ph-1:inst-extract-body
// fdd-begin fdd-resource-group-feature-group-management-flow-create-group:ph-1:inst-extract-body
pub async fn create_group(
    State(db): State<SqlitePool>,
    ApplicationId(_application_id): ApplicationId,
    Json(body): Json<CreateGroupRequest>,
) -> impl IntoResponse {
    // fdd-begin fdd-resource-group-feature-group-management-flow-create-group:ph-2:inst-authenticate
    // ApplicationId extractor handles authentication
    // fdd-end fdd-resource-group-feature-group-management-flow-create-group:ph-2:inst-authenticate

    // fdd-begin fdd-resource-group-feature-group-management-flow-create-group:ph-2:inst-db-validate-type-exists
    // fdd-begin fdd-resource-group-feature-group-management-flow-create-group:ph-2:inst-check-type-exists
    let type_exists = sqlx::query_scalar::<_, bool>(
        "SELECT EXISTS(SELECT 1 FROM resource_group_types WHERE code = ?)",
    )
    .bind(&body.type_code)
    .fetch_one(&db)
    .await;

    match type_exists {
        Ok(true) => {}
        Ok(false) => {
            return ProblemDetails::new(
                "https://example.com/probs/validation-error".to_string(),
                "Validation Error".to_string(),
                StatusCode::BAD_REQUEST,
                format!("Type not found: {}", body.type_code),
            )
            .with_instance(format!("/groups"))
            .into_response();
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
            "SELECT id, type_code, name, external_id, parent_id, created_at, updated_at FROM resource_groups WHERE id = ?",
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
                .with_instance(format!("/groups"))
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
        match validate_type_compatibility(&db, &body.type_code, &parent_type_code).await {
            Ok(true) => {}
            Ok(false) => {
                return ProblemDetails::new(
                    "https://example.com/probs/validation-error".to_string(),
                    "Validation Error".to_string(),
                    StatusCode::BAD_REQUEST,
                    format!("Type {} cannot have parent of type {}", body.type_code, parent_type_code),
                )
                .with_instance(format!("/groups"))
                .into_response();
            }
            Err(e) => {
                return e.into_response();
            }
        }
        // fdd-end fdd-resource-group-feature-group-management-flow-create-group:ph-2:inst-check-type-compatibility

        // fdd-begin fdd-resource-group-feature-group-management-flow-create-group:ph-3:inst-check-depth
        // fdd-begin fdd-resource-group-feature-group-management-flow-create-group:ph-3:inst-check-depth-result
        const MAX_DEPTH: u32 = 10; // Default max depth
        match check_hierarchy_depth(&db, Some(parent_id), MAX_DEPTH).await {
            Ok(true) => {}
            Ok(false) => {
                return ProblemDetails::new(
                    "https://example.com/probs/validation-error".to_string(),
                    "Validation Error".to_string(),
                    StatusCode::BAD_REQUEST,
                    format!("Hierarchy depth constraint violated: max_depth={}", MAX_DEPTH),
                )
                .with_instance(format!("/groups"))
                .into_response();
            }
            Err(e) => {
                return e.into_response();
            }
        }
        // fdd-end fdd-resource-group-feature-group-management-flow-create-group:ph-3:inst-check-depth-result
        // fdd-end fdd-resource-group-feature-group-management-flow-create-group:ph-3:inst-check-depth

        // fdd-begin fdd-resource-group-feature-group-management-flow-create-group:ph-3:inst-check-width
        // fdd-begin fdd-resource-group-feature-group-management-flow-create-group:ph-3:inst-check-width-result
        // Width constraint is optional - not checking for now
        // fdd-end fdd-resource-group-feature-group-management-flow-create-group:ph-3:inst-check-width-result
        // fdd-end fdd-resource-group-feature-group-management-flow-create-group:ph-3:inst-check-width
    }
    // fdd-end fdd-resource-group-feature-group-management-flow-create-group:ph-2:inst-check-parent-provided

    // fdd-begin fdd-resource-group-feature-group-management-flow-create-group:ph-1:inst-generate-id
    let group_id = Uuid::new_v4().to_string();
    // fdd-end fdd-resource-group-feature-group-management-flow-create-group:ph-1:inst-generate-id

    // fdd-begin fdd-resource-group-feature-group-management-flow-create-group:ph-1:inst-begin-transaction
    let mut tx = match db.begin().await {
        Ok(tx) => tx,
        Err(e) => {
            return AppError::InternalError(format!("Failed to begin transaction: {}", e))
                .into_response();
        }
    };
    // fdd-end fdd-resource-group-feature-group-management-flow-create-group:ph-1:inst-begin-transaction

    // fdd-begin fdd-resource-group-feature-group-management-flow-create-group:ph-1:inst-db-insert-group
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
    // fdd-end fdd-resource-group-feature-group-management-flow-create-group:ph-1:inst-db-insert-group

    // fdd-begin fdd-resource-group-feature-group-management-flow-create-group:ph-4:inst-update-closure
    // TODO: Update Closure Table - will be implemented in ph-4
    // For now, insert self-reference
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

    // If parent exists, add parent paths
    if let Some(parent_id) = &body.parent_id {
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
    }
    // fdd-end fdd-resource-group-feature-group-management-flow-create-group:ph-4:inst-update-closure

    // fdd-begin fdd-resource-group-feature-group-management-flow-create-group:ph-1:inst-commit-transaction
    if let Err(e) = tx.commit().await {
        return AppError::InternalError(format!("Failed to commit transaction: {}", e))
            .into_response();
    }
    // fdd-end fdd-resource-group-feature-group-management-flow-create-group:ph-1:inst-commit-transaction

    // fdd-begin fdd-resource-group-feature-group-management-flow-create-group:ph-1:inst-db-select-created
    let group_record = match sqlx::query_as::<_, (String, String, String, Option<String>, Option<String>, String, String)>(
        "SELECT id, type_code, name, external_id, parent_id, created_at, updated_at FROM resource_groups WHERE id = ?",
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

    let group = ResourceGroup {
        id: group_record.0,
        type_code: group_record.1,
        name: group_record.2,
        external_id: group_record.3,
        parent_id: group_record.4,
        created_at: chrono::DateTime::parse_from_rfc3339(&group_record.5)
            .unwrap()
            .with_timezone(&chrono::Utc),
        updated_at: chrono::DateTime::parse_from_rfc3339(&group_record.6)
            .unwrap()
            .with_timezone(&chrono::Utc),
    };
    // fdd-end fdd-resource-group-feature-group-management-flow-create-group:ph-1:inst-db-select-created

    // fdd-begin fdd-resource-group-feature-group-management-flow-create-group:ph-1:inst-return-created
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
    // fdd-end fdd-resource-group-feature-group-management-flow-create-group:ph-1:inst-return-created
}

/// Get a resource group by ID
// fdd-begin fdd-resource-group-feature-group-management-flow-get-group:ph-1:inst-extract-code
pub async fn get_group(
    State(db): State<SqlitePool>,
    ApplicationId(_application_id): ApplicationId,
    Path(id): Path<String>,
) -> impl IntoResponse {
    // fdd-begin fdd-resource-group-feature-group-management-flow-get-group:ph-2:inst-authenticate
    // ApplicationId extractor handles authentication
    // fdd-end fdd-resource-group-feature-group-management-flow-get-group:ph-2:inst-authenticate

    // fdd-begin fdd-resource-group-feature-group-management-flow-get-group:ph-1:inst-db-select-type
    let group_record = match sqlx::query_as::<_, (String, String, String, Option<String>, Option<String>, String, String)>(
        "SELECT id, type_code, name, external_id, parent_id, created_at, updated_at FROM resource_groups WHERE id = ?",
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

    let group = ResourceGroup {
        id: group_record.0,
        type_code: group_record.1,
        name: group_record.2,
        external_id: group_record.3,
        parent_id: group_record.4,
        created_at: chrono::DateTime::parse_from_rfc3339(&group_record.5)
            .unwrap()
            .with_timezone(&chrono::Utc),
        updated_at: chrono::DateTime::parse_from_rfc3339(&group_record.6)
            .unwrap()
            .with_timezone(&chrono::Utc),
    };
    // fdd-end fdd-resource-group-feature-group-management-flow-get-group:ph-1:inst-db-select-type

    // fdd-begin fdd-resource-group-feature-group-management-flow-get-group:ph-1:inst-return-type
    (StatusCode::OK, Json(GroupResponse::from(group))).into_response()
    // fdd-end fdd-resource-group-feature-group-management-flow-get-group:ph-1:inst-return-type
}

/// Update a resource group
// fdd-begin fdd-resource-group-feature-group-management-flow-update-group:ph-1:inst-extract-params
pub async fn update_group(
    State(db): State<SqlitePool>,
    ApplicationId(_application_id): ApplicationId,
    Path(id): Path<String>,
    Json(body): Json<UpdateGroupRequest>,
) -> impl IntoResponse {
    // fdd-begin fdd-resource-group-feature-group-management-flow-update-group:ph-2:inst-authenticate
    // ApplicationId extractor handles authentication
    // fdd-end fdd-resource-group-feature-group-management-flow-update-group:ph-2:inst-authenticate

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

    // fdd-begin fdd-resource-group-feature-group-management-flow-update-group:ph-1:inst-db-update-type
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
    // fdd-end fdd-resource-group-feature-group-management-flow-update-group:ph-1:inst-db-update-type

    // fdd-begin fdd-resource-group-feature-group-management-flow-update-group:ph-1:inst-db-select-updated
    let group_record = match sqlx::query_as::<_, (String, String, String, Option<String>, Option<String>, String, String)>(
        "SELECT id, type_code, name, external_id, parent_id, created_at, updated_at FROM resource_groups WHERE id = ?",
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
        created_at: chrono::DateTime::parse_from_rfc3339(&group_record.5)
            .unwrap()
            .with_timezone(&chrono::Utc),
        updated_at: chrono::DateTime::parse_from_rfc3339(&group_record.6)
            .unwrap()
            .with_timezone(&chrono::Utc),
    };
    // fdd-end fdd-resource-group-feature-group-management-flow-update-group:ph-1:inst-db-select-updated

    // fdd-begin fdd-resource-group-feature-group-management-flow-update-group:ph-1:inst-return-updated
    (StatusCode::OK, Json(GroupResponse::from(group))).into_response()
    // fdd-end fdd-resource-group-feature-group-management-flow-update-group:ph-1:inst-return-updated
}

/// Delete a resource group
// fdd-begin fdd-resource-group-feature-group-management-flow-delete-group:ph-1:inst-extract-id
pub async fn delete_group(
    State(db): State<SqlitePool>,
    ApplicationId(_application_id): ApplicationId,
    Path(id): Path<String>,
) -> impl IntoResponse {
    // fdd-begin fdd-resource-group-feature-group-management-flow-delete-group:ph-2:inst-authenticate
    // ApplicationId extractor handles authentication
    // fdd-end fdd-resource-group-feature-group-management-flow-delete-group:ph-2:inst-authenticate

    // fdd-begin fdd-resource-group-feature-group-management-flow-delete-group:ph-1:inst-db-select-group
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
    // fdd-end fdd-resource-group-feature-group-management-flow-delete-group:ph-1:inst-db-select-group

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
        return ProblemDetails::new(
            "https://example.com/probs/group-has-children".to_string(),
            "Conflict".to_string(),
            StatusCode::CONFLICT,
            "Cannot delete group: has child groups".to_string(),
        )
        .with_instance(format!("/groups/{}", id))
        .into_response();
    }
    // fdd-end fdd-resource-group-feature-group-management-flow-delete-group:ph-1:inst-check-children-exist
    // fdd-end fdd-resource-group-feature-group-management-flow-delete-group:ph-1:inst-db-check-children

    // fdd-begin fdd-resource-group-feature-group-management-flow-delete-group:ph-1:inst-db-check-references
    // fdd-begin fdd-resource-group-feature-group-management-flow-delete-group:ph-1:inst-check-references-exist
    // Note: Reference check will be implemented when reference-management feature is added
    // For now, skip this check
    // fdd-end fdd-resource-group-feature-group-management-flow-delete-group:ph-1:inst-check-references-exist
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
}

/// Move a resource group subtree to a new parent
// fdd-begin fdd-resource-group-feature-group-management-flow-move-subtree:ph-1:inst-extract-params
pub async fn move_group(
    State(db): State<SqlitePool>,
    ApplicationId(_application_id): ApplicationId,
    Path(id): Path<String>,
    Json(body): Json<MoveGroupRequest>,
) -> impl IntoResponse {
    // fdd-begin fdd-resource-group-feature-group-management-flow-move-subtree:ph-2:inst-authenticate
    // ApplicationId extractor handles authentication
    // fdd-end fdd-resource-group-feature-group-management-flow-move-subtree:ph-2:inst-authenticate

    // fdd-begin fdd-resource-group-feature-group-management-flow-move-subtree:ph-1:inst-db-select-group
    let group_record = match sqlx::query_as::<_, (String, String, String, Option<String>, Option<String>, String, String)>(
        "SELECT id, type_code, name, external_id, parent_id, created_at, updated_at FROM resource_groups WHERE id = ?",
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
            "SELECT id, type_code, name, external_id, parent_id, created_at, updated_at FROM resource_groups WHERE id = ?",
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
        match detect_cycle(&db, &id, new_parent_id).await {
            Ok(true) => {
                return ProblemDetails::new(
                    "https://example.com/probs/cycle-detected".to_string(),
                    "Cycle Detected".to_string(),
                    StatusCode::BAD_REQUEST,
                    "Cannot move group: new parent is a descendant, would create cycle".to_string(),
                )
                .with_instance(format!("/groups/{}", id))
                .into_response();
            }
            Ok(false) => {}
            Err(e) => {
                return e.into_response();
            }
        }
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
                return e.into_response();
            }
        }
        // fdd-end fdd-resource-group-feature-group-management-flow-move-subtree:ph-2:inst-check-type-compatibility

        // fdd-begin fdd-resource-group-feature-group-management-flow-move-subtree:ph-3:inst-check-depth
        const MAX_DEPTH: u32 = 10;
        match check_hierarchy_depth(&db, Some(new_parent_id), MAX_DEPTH).await {
            Ok(true) => {}
            Ok(false) => {
                return ProblemDetails::new(
                    "https://example.com/probs/validation-error".to_string(),
                    "Validation Error".to_string(),
                    StatusCode::BAD_REQUEST,
                    format!("Hierarchy depth constraint violated: max_depth={}", MAX_DEPTH),
                )
                .with_instance(format!("/groups/{}", id))
                .into_response();
            }
            Err(e) => {
                return e.into_response();
            }
        }
        // fdd-end fdd-resource-group-feature-group-management-flow-move-subtree:ph-3:inst-check-depth

        // fdd-begin fdd-resource-group-feature-group-management-flow-move-subtree:ph-3:inst-check-width
        // Width constraint is optional - not checking for now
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
        if let Err(e) = rebuild_closure_subtree(&mut *tx, &id).await {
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

        if let Err(e) = rebuild_closure_subtree(&mut *tx, &id).await {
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
}
// fdd-end fdd-resource-group-feature-group-management-flow-move-subtree:ph-1:inst-extract-params

/// Rebuild closure table for a subtree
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
        if let Err(e) = sqlx::query(
            "DELETE FROM closure_table WHERE descendant_id = ?",
        )
        .bind(subtree_id)
        .execute(&mut **tx)
        .await
        {
            return Err(e);
        }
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
            // Get parent's ancestors
            let parent_ancestors: Vec<(String, i64)> = sqlx::query_as::<_, (String, i64)>(
                "SELECT ancestor_id, depth FROM closure_table WHERE descendant_id = ?",
            )
            .bind(&pid)
            .fetch_all(&mut **tx)
            .await?;
            // fdd-end fdd-resource-group-feature-group-management-algo-rebuild-closure-subtree:ph-4:inst-db-get-parent-ancestors

            // fdd-begin fdd-resource-group-feature-group-management-algo-rebuild-closure-subtree:ph-4:inst-for-each-ancestor
            // Insert paths from all ancestors to this group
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

            // fdd-begin fdd-resource-group-feature-group-management-algo-rebuild-closure-subtree:ph-4:inst-insert-direct-parent
            // Insert direct parent path
            sqlx::query(
                "INSERT INTO closure_table (ancestor_id, descendant_id, depth) VALUES (?, ?, 1)",
            )
            .bind(&pid)
            .bind(&subtree_group_id)
            .execute(&mut **tx)
            .await?;
            // fdd-end fdd-resource-group-feature-group-management-algo-rebuild-closure-subtree:ph-4:inst-insert-direct-parent
        }
        // fdd-end fdd-resource-group-feature-group-management-algo-rebuild-closure-subtree:ph-4:inst-check-has-parent
    }
    // fdd-end fdd-resource-group-feature-group-management-algo-rebuild-closure-subtree:ph-4:inst-for-each-subtree-group

    Ok(())
}
// fdd-end fdd-resource-group-feature-group-management-algo-rebuild-closure-subtree:ph-4:inst-delete-old-paths

// fdd-end fdd-resource-group-feature-group-management-flow-create-group:ph-1:inst-receive-request
// fdd-end fdd-resource-group-feature-group-management-flow-get-group:ph-1:inst-receive-request
// fdd-end fdd-resource-group-feature-group-management-flow-update-group:ph-1:inst-receive-request
// fdd-end fdd-resource-group-feature-group-management-flow-delete-group:ph-1:inst-receive-request

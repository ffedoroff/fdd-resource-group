// fdd-begin fdd-resource-group-feature-reference-management-flow-create-reference:ph-1:inst-receive-request
// fdd-begin fdd-resource-group-feature-reference-management-flow-list-references:ph-1:inst-receive-request
// fdd-begin fdd-resource-group-feature-reference-management-flow-delete-reference:ph-1:inst-receive-request
use axum::{
    extract::{Path, State},
    http::{header, StatusCode},
    response::IntoResponse,
    Json,
};
use sqlx::SqlitePool;
use uuid::Uuid;

use crate::api::extractors::ApplicationId;
use crate::domain::ResourceGroupReference;
use crate::error::{AppError, ProblemDetails};
use crate::references::{CreateReferenceRequest, ReferenceResponse};
use crate::utils::parse_rfc3339_timestamp;

/// Create a new reference for a resource group
// fdd-begin fdd-resource-group-feature-reference-management-flow-create-reference:ph-1:inst-extract-params
pub async fn create_reference(
    State(db): State<SqlitePool>,
    ApplicationId(_application_id): ApplicationId,
    Path(group_id): Path<String>,
    Json(body): Json<CreateReferenceRequest>,
) -> impl IntoResponse {
    // fdd-begin fdd-resource-group-feature-reference-management-flow-create-reference:ph-2:inst-authenticate
    // ApplicationId extractor handles authentication
    // fdd-end fdd-resource-group-feature-reference-management-flow-create-reference:ph-2:inst-authenticate

    // fdd-begin fdd-resource-group-feature-reference-management-flow-create-reference:ph-1:inst-db-select-group
    let group_exists = sqlx::query_scalar::<_, bool>(
        "SELECT EXISTS(SELECT 1 FROM resource_groups WHERE id = ?)",
    )
    .bind(&group_id)
    .fetch_one(&db)
    .await;

    match group_exists {
        Ok(true) => {}
        Ok(false) => {
            // fdd-begin fdd-resource-group-feature-reference-management-flow-create-reference:ph-2:inst-return-not-found
            return ProblemDetails::new(
                "https://example.com/probs/not-found".to_string(),
                "Not Found".to_string(),
                StatusCode::NOT_FOUND,
                format!("Group not found: {}", group_id),
            )
            .with_instance(format!("/groups/{}", group_id))
            .into_response();
            // fdd-end fdd-resource-group-feature-reference-management-flow-create-reference:ph-2:inst-return-not-found
        }
        Err(e) => {
            return AppError::InternalError(format!("Database error: {}", e)).into_response();
        }
    }
    // fdd-end fdd-resource-group-feature-reference-management-flow-create-reference:ph-1:inst-db-select-group

    // fdd-begin fdd-resource-group-feature-reference-management-flow-create-reference:ph-1:inst-validate-resource-id
    // fdd-begin fdd-resource-group-feature-reference-management-flow-create-reference:ph-1:inst-check-resource-id
    if body.external_resource_id.is_empty() {
        // fdd-begin fdd-resource-group-feature-reference-management-flow-create-reference:ph-2:inst-return-resource-id-error
        return ProblemDetails::new(
            "https://example.com/probs/validation-error".to_string(),
            "Validation Error".to_string(),
            StatusCode::BAD_REQUEST,
            "external_resource_id is required".to_string(),
        )
        .with_instance(format!("/groups/{}/references", group_id))
        .into_response();
        // fdd-end fdd-resource-group-feature-reference-management-flow-create-reference:ph-2:inst-return-resource-id-error
    }
    // fdd-end fdd-resource-group-feature-reference-management-flow-create-reference:ph-1:inst-check-resource-id
    // fdd-end fdd-resource-group-feature-reference-management-flow-create-reference:ph-1:inst-validate-resource-id

    // fdd-begin fdd-resource-group-feature-reference-management-flow-create-reference:ph-1:inst-validate-resource-type
    // fdd-begin fdd-resource-group-feature-reference-management-flow-create-reference:ph-1:inst-check-resource-type
    if body.external_resource_type.is_empty() {
        // fdd-begin fdd-resource-group-feature-reference-management-flow-create-reference:ph-2:inst-return-resource-type-error
        return ProblemDetails::new(
            "https://example.com/probs/validation-error".to_string(),
            "Validation Error".to_string(),
            StatusCode::BAD_REQUEST,
            "external_resource_type is required".to_string(),
        )
        .with_instance(format!("/groups/{}/references", group_id))
        .into_response();
        // fdd-end fdd-resource-group-feature-reference-management-flow-create-reference:ph-2:inst-return-resource-type-error
    }
    // fdd-end fdd-resource-group-feature-reference-management-flow-create-reference:ph-1:inst-check-resource-type
    // fdd-end fdd-resource-group-feature-reference-management-flow-create-reference:ph-1:inst-validate-resource-type

    // fdd-begin fdd-resource-group-feature-reference-management-flow-create-reference:ph-1:inst-db-check-duplicate
    // fdd-begin fdd-resource-group-feature-reference-management-flow-create-reference:ph-1:inst-check-duplicate
    let duplicate_exists = sqlx::query_scalar::<_, bool>(
        "SELECT EXISTS(SELECT 1 FROM resource_group_references WHERE group_id = ? AND external_resource_id = ? AND external_resource_type = ?)",
    )
    .bind(&group_id)
    .bind(&body.external_resource_id)
    .bind(&body.external_resource_type)
    .fetch_one(&db)
    .await;

    match duplicate_exists {
        Ok(true) => {
            // fdd-begin fdd-resource-group-feature-reference-management-flow-create-reference:ph-2:inst-return-duplicate-error
            return ProblemDetails::new(
                "https://example.com/probs/reference-already-exists".to_string(),
                "Conflict".to_string(),
                StatusCode::CONFLICT,
                "Reference already exists for this group and external resource".to_string(),
            )
            .with_instance(format!("/groups/{}/references", group_id))
            .into_response();
            // fdd-end fdd-resource-group-feature-reference-management-flow-create-reference:ph-2:inst-return-duplicate-error
        }
        Ok(false) => {}
        Err(e) => {
            return AppError::InternalError(format!("Database error: {}", e)).into_response();
        }
    }
    // fdd-end fdd-resource-group-feature-reference-management-flow-create-reference:ph-1:inst-check-duplicate
    // fdd-end fdd-resource-group-feature-reference-management-flow-create-reference:ph-1:inst-db-check-duplicate

    // fdd-begin fdd-resource-group-feature-reference-management-flow-create-reference:ph-1:inst-generate-id
    let reference_id = Uuid::new_v4().to_string();
    // fdd-end fdd-resource-group-feature-reference-management-flow-create-reference:ph-1:inst-generate-id

    // fdd-begin fdd-resource-group-feature-reference-management-flow-create-reference:ph-1:inst-db-insert-reference
    if let Err(e) = sqlx::query(
        "INSERT INTO resource_group_references (id, group_id, external_resource_id, external_resource_type, created_at) VALUES (?, ?, ?, ?, datetime('now'))",
    )
    .bind(&reference_id)
    .bind(&group_id)
    .bind(&body.external_resource_id)
    .bind(&body.external_resource_type)
    .execute(&db)
    .await
    {
        return AppError::InternalError(format!("Database error: {}", e)).into_response();
    }
    // fdd-end fdd-resource-group-feature-reference-management-flow-create-reference:ph-1:inst-db-insert-reference

    // fdd-begin fdd-resource-group-feature-reference-management-flow-create-reference:ph-1:inst-db-select-created
    let reference_record = match sqlx::query_as::<_, (String, String, String, String, String)>(
        "SELECT id, group_id, external_resource_id, external_resource_type, created_at FROM resource_group_references WHERE id = ?",
    )
    .bind(&reference_id)
    .fetch_one(&db)
    .await
    {
        Ok(record) => record,
        Err(e) => {
            return AppError::InternalError(format!("Database error: {}", e)).into_response();
        }
    };

    let reference = ResourceGroupReference {
        id: reference_record.0,
        group_id: reference_record.1,
        external_resource_id: reference_record.2,
        external_resource_type: reference_record.3,
        created_at: match parse_rfc3339_timestamp(&reference_record.4) {
            Ok(dt) => dt,
            Err(e) => return e.into_response(),
        },
    };
    // fdd-end fdd-resource-group-feature-reference-management-flow-create-reference:ph-1:inst-db-select-created

    // fdd-begin fdd-resource-group-feature-reference-management-flow-create-reference:ph-1:inst-return-created
    let response = ReferenceResponse::from(reference);
    (
        StatusCode::CREATED,
        [(
            header::LOCATION,
            format!("/groups/{}/references/{}", group_id, response.id),
        )],
        Json(response),
    )
        .into_response()
    // fdd-end fdd-resource-group-feature-reference-management-flow-create-reference:ph-1:inst-return-created
}
// fdd-end fdd-resource-group-feature-reference-management-flow-create-reference:ph-1:inst-extract-params

/// List all references for a resource group
// fdd-begin fdd-resource-group-feature-reference-management-flow-list-references:ph-1:inst-extract-id
pub async fn list_references(
    State(db): State<SqlitePool>,
    ApplicationId(_application_id): ApplicationId,
    Path(group_id): Path<String>,
) -> impl IntoResponse {
    // fdd-begin fdd-resource-group-feature-reference-management-flow-list-references:ph-2:inst-authenticate
    // ApplicationId extractor handles authentication
    // fdd-end fdd-resource-group-feature-reference-management-flow-list-references:ph-2:inst-authenticate

    // fdd-begin fdd-resource-group-feature-reference-management-flow-list-references:ph-1:inst-db-select-group
    let group_exists = sqlx::query_scalar::<_, bool>(
        "SELECT EXISTS(SELECT 1 FROM resource_groups WHERE id = ?)",
    )
    .bind(&group_id)
    .fetch_one(&db)
    .await;

    match group_exists {
        Ok(true) => {}
        Ok(false) => {
            // fdd-begin fdd-resource-group-feature-reference-management-flow-list-references:ph-2:inst-return-not-found
            return ProblemDetails::new(
                "https://example.com/probs/not-found".to_string(),
                "Not Found".to_string(),
                StatusCode::NOT_FOUND,
                format!("Group not found: {}", group_id),
            )
            .with_instance(format!("/groups/{}", group_id))
            .into_response();
            // fdd-end fdd-resource-group-feature-reference-management-flow-list-references:ph-2:inst-return-not-found
        }
        Err(e) => {
            return AppError::InternalError(format!("Database error: {}", e)).into_response();
        }
    }
    // fdd-end fdd-resource-group-feature-reference-management-flow-list-references:ph-1:inst-db-select-group

    // fdd-begin fdd-resource-group-feature-reference-management-flow-list-references:ph-1:inst-db-select-references
    let references = match sqlx::query_as::<_, (String, String, String, String, String)>(
        "SELECT id, group_id, external_resource_id, external_resource_type, created_at FROM resource_group_references WHERE group_id = ? ORDER BY created_at DESC",
    )
    .bind(&group_id)
    .fetch_all(&db)
    .await
    {
        Ok(records) => records,
        Err(e) => {
            return AppError::InternalError(format!("Database error: {}", e)).into_response();
        }
    };

    let response: Result<Vec<ReferenceResponse>, ProblemDetails> = references
        .into_iter()
        .map(|(id, group_id, external_resource_id, external_resource_type, created_at_str)| {
            let created_at = parse_rfc3339_timestamp(&created_at_str)?;
            Ok(ReferenceResponse::from(ResourceGroupReference {
                id,
                group_id,
                external_resource_id,
                external_resource_type,
                created_at,
            }))
        })
        .collect();
    
    let response = match response {
        Ok(resp) => resp,
        Err(e) => return e.into_response(),
    };
    // fdd-end fdd-resource-group-feature-reference-management-flow-list-references:ph-1:inst-db-select-references

    // fdd-begin fdd-resource-group-feature-reference-management-flow-list-references:ph-1:inst-return-references
    (StatusCode::OK, Json(response)).into_response()
    // fdd-end fdd-resource-group-feature-reference-management-flow-list-references:ph-1:inst-return-references
}
// fdd-end fdd-resource-group-feature-reference-management-flow-list-references:ph-1:inst-extract-id

/// Delete a reference
// fdd-begin fdd-resource-group-feature-reference-management-flow-delete-reference:ph-1:inst-extract-params
pub async fn delete_reference(
    State(db): State<SqlitePool>,
    ApplicationId(_application_id): ApplicationId,
    Path((group_id, reference_id)): Path<(String, String)>,
) -> impl IntoResponse {
    // fdd-begin fdd-resource-group-feature-reference-management-flow-delete-reference:ph-2:inst-authenticate
    // ApplicationId extractor handles authentication
    // fdd-end fdd-resource-group-feature-reference-management-flow-delete-reference:ph-2:inst-authenticate

    // fdd-begin fdd-resource-group-feature-reference-management-flow-delete-reference:ph-1:inst-db-select-group
    let group_exists = sqlx::query_scalar::<_, bool>(
        "SELECT EXISTS(SELECT 1 FROM resource_groups WHERE id = ?)",
    )
    .bind(&group_id)
    .fetch_one(&db)
    .await;

    match group_exists {
        Ok(true) => {}
        Ok(false) => {
            // fdd-begin fdd-resource-group-feature-reference-management-flow-delete-reference:ph-2:inst-return-group-not-found
            return ProblemDetails::new(
                "https://example.com/probs/not-found".to_string(),
                "Not Found".to_string(),
                StatusCode::NOT_FOUND,
                format!("Group not found: {}", group_id),
            )
            .with_instance(format!("/groups/{}", group_id))
            .into_response();
            // fdd-end fdd-resource-group-feature-reference-management-flow-delete-reference:ph-2:inst-return-group-not-found
        }
        Err(e) => {
            return AppError::InternalError(format!("Database error: {}", e)).into_response();
        }
    }
    // fdd-end fdd-resource-group-feature-reference-management-flow-delete-reference:ph-1:inst-db-select-group

    // fdd-begin fdd-resource-group-feature-reference-management-flow-delete-reference:ph-1:inst-db-select-reference
    // fdd-begin fdd-resource-group-feature-reference-management-flow-delete-reference:ph-1:inst-check-reference-found
    let reference_exists = sqlx::query_scalar::<_, bool>(
        "SELECT EXISTS(SELECT 1 FROM resource_group_references WHERE id = ? AND group_id = ?)",
    )
    .bind(&reference_id)
    .bind(&group_id)
    .fetch_one(&db)
    .await;

    match reference_exists {
        Ok(true) => {}
        Ok(false) => {
            // fdd-begin fdd-resource-group-feature-reference-management-flow-delete-reference:ph-2:inst-return-reference-not-found
            return ProblemDetails::new(
                "https://example.com/probs/not-found".to_string(),
                "Not Found".to_string(),
                StatusCode::NOT_FOUND,
                format!("Reference not found: {}", reference_id),
            )
            .with_instance(format!("/groups/{}/references/{}", group_id, reference_id))
            .into_response();
            // fdd-end fdd-resource-group-feature-reference-management-flow-delete-reference:ph-2:inst-return-reference-not-found
        }
        Err(e) => {
            return AppError::InternalError(format!("Database error: {}", e)).into_response();
        }
    }
    // fdd-end fdd-resource-group-feature-reference-management-flow-delete-reference:ph-1:inst-check-reference-found
    // fdd-end fdd-resource-group-feature-reference-management-flow-delete-reference:ph-1:inst-db-select-reference

    // fdd-begin fdd-resource-group-feature-reference-management-flow-delete-reference:ph-1:inst-db-delete-reference
    if let Err(e) = sqlx::query("DELETE FROM resource_group_references WHERE id = ?")
        .bind(&reference_id)
        .execute(&db)
        .await
    {
        return AppError::InternalError(format!("Database error: {}", e)).into_response();
    }
    // fdd-end fdd-resource-group-feature-reference-management-flow-delete-reference:ph-1:inst-db-delete-reference

    // fdd-begin fdd-resource-group-feature-reference-management-flow-delete-reference:ph-1:inst-return-deleted
    StatusCode::NO_CONTENT.into_response()
    // fdd-end fdd-resource-group-feature-reference-management-flow-delete-reference:ph-1:inst-return-deleted
}
// fdd-end fdd-resource-group-feature-reference-management-flow-delete-reference:ph-1:inst-extract-params

// fdd-end fdd-resource-group-feature-reference-management-flow-create-reference:ph-1:inst-receive-request
// fdd-end fdd-resource-group-feature-reference-management-flow-list-references:ph-1:inst-receive-request
// fdd-end fdd-resource-group-feature-reference-management-flow-delete-reference:ph-1:inst-receive-request

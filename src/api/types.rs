// fdd-begin fdd-resource-group-feature-type-management-flow-create-type:ph-1:inst-receive-request
// fdd-begin fdd-resource-group-feature-type-management-flow-get-type:ph-1:inst-receive-request
// fdd-begin fdd-resource-group-feature-type-management-flow-update-type:ph-1:inst-receive-request
// fdd-begin fdd-resource-group-feature-type-management-flow-delete-type:ph-1:inst-receive-request
// fdd-begin fdd-resource-group-feature-type-management-flow-list-types:ph-1:inst-receive-request
use axum::{
    extract::{Path, State},
    http::{header, StatusCode},
    response::IntoResponse,
    Json,
};
use sqlx::SqlitePool;

use crate::api::extractors::ApplicationId;
use crate::domain::ResourceGroupType;
use crate::error::{AppError, ProblemDetails};
use crate::types::{CreateTypeRequest, TypeResponse, UpdateTypeRequest};
use crate::types::validation::{
    check_type_code_exists, check_type_in_use, check_type_ownership,
    validate_parent_types, validate_type_code_format,
};
use crate::utils::parse_rfc3339_timestamp;

/// Create a new resource group type.
///
/// # Request
///
/// Accepts a JSON body with:
/// - `code`: Type code (1-63 characters, no spaces, case-insensitive unique)
/// - `allowed_parent_types`: Array of allowed parent type codes
///
/// # Response
///
/// Returns `201 Created` with the created type data and `Location` header on success.
/// Returns `400 Bad Request` with RFC-9457 Problem Details for validation errors.
/// Returns `409 Conflict` if type code already exists.
///
/// # Errors
///
/// - `400 Bad Request`: Invalid type code format or invalid parent type codes
/// - `409 Conflict`: Type code already exists
/// - `401 Unauthorized`: Missing or invalid bearer token
/// - `500 Internal Server Error`: Database or serialization errors
// @fdd-flow:fdd-resource-group-feature-type-management-flow-create-type:ph-1
// @fdd-flow:fdd-resource-group-feature-type-management-flow-create-type:ph-2
// @fdd-req:fdd-resource-group-feature-type-management-req-create-type:ph-1
// @fdd-req:fdd-resource-group-feature-type-management-req-create-type:ph-2
// @fdd-algo:fdd-resource-group-feature-type-management-algo-validate-code-format:ph-2
// @fdd-algo:fdd-resource-group-feature-type-management-algo-validate-parent-types:ph-2
// fdd-begin fdd-resource-group-feature-type-management-req-create-type:ph-1:inst-extract-body
// fdd-begin fdd-resource-group-feature-type-management-flow-create-type:ph-1:inst-extract-body
pub async fn create_type(
    State(db): State<SqlitePool>,
    ApplicationId(application_id): ApplicationId,
    Json(body): Json<CreateTypeRequest>,
) -> impl IntoResponse {
    // Authentication handled by ApplicationId extractor

    // fdd-begin fdd-resource-group-feature-type-management-algo-validate-code-format:ph-2:inst-check-empty
    // fdd-begin fdd-resource-group-feature-type-management-flow-create-type:ph-2:inst-validate-code-format
    if let Err(e) = validate_type_code_format(&body.code) {
        return e.into_response();
    }
    // fdd-end fdd-resource-group-feature-type-management-flow-create-type:ph-2:inst-validate-code-format
    // fdd-end fdd-resource-group-feature-type-management-algo-validate-code-format:ph-2:inst-check-empty

    // fdd-begin fdd-resource-group-feature-type-management-flow-create-type:ph-2:inst-normalize-code
    // fdd-begin fdd-resource-group-feature-type-management-flow-create-type:ph-2:inst-db-check-duplicate
    // fdd-begin fdd-resource-group-feature-type-management-flow-create-type:ph-2:inst-check-duplicate
    let type_exists = match check_type_code_exists(&db, &body.code).await {
        Ok(exists) => exists,
        Err(e) => {
            return AppError::InternalError(format!("Database error: {}", e)).into_response();
        }
    };
    if type_exists {
        return ProblemDetails::new(
            "https://example.com/probs/type-already-exists".to_string(),
            "Type Already Exists".to_string(),
            StatusCode::CONFLICT,
            format!("Type code already exists: {}", body.code),
        )
        .with_instance(format!("/types/{}", body.code))
        .into_response();
    }
    // fdd-end fdd-resource-group-feature-type-management-flow-create-type:ph-2:inst-check-duplicate
    // fdd-end fdd-resource-group-feature-type-management-flow-create-type:ph-2:inst-db-check-duplicate
    // fdd-end fdd-resource-group-feature-type-management-flow-create-type:ph-2:inst-normalize-code

    // fdd-begin fdd-resource-group-feature-type-management-algo-validate-parent-types:ph-2:inst-for-each-parent
    // fdd-begin fdd-resource-group-feature-type-management-flow-create-type:ph-2:inst-check-parent-types
    if !body.allowed_parent_types.is_empty() {
        // fdd-begin fdd-resource-group-feature-type-management-flow-create-type:ph-2:inst-for-each-parent
        if let Err(e) = validate_parent_types(&db, &body.allowed_parent_types).await {
            return e.into_response();
        }
        // fdd-end fdd-resource-group-feature-type-management-flow-create-type:ph-2:inst-for-each-parent
    }
    // fdd-end fdd-resource-group-feature-type-management-flow-create-type:ph-2:inst-check-parent-types
    // fdd-end fdd-resource-group-feature-type-management-algo-validate-parent-types:ph-2:inst-for-each-parent

    // fdd-begin fdd-resource-group-feature-type-management-flow-create-type:ph-2:inst-set-owner
    // fdd-begin fdd-resource-group-feature-type-management-flow-create-type:ph-2:inst-set-owner-type
    // fdd-begin fdd-resource-group-feature-type-management-flow-create-type:ph-1:inst-db-insert-type
    let allowed_parent_types_json = match serde_json::to_string(&body.allowed_parent_types) {
        Ok(json) => json,
        Err(e) => {
            return AppError::InternalError(format!("Failed to serialize parent types: {}", e))
                .into_response();
        }
    };

    if let Err(e) = sqlx::query(
        "INSERT INTO resource_group_types (code, allowed_parent_types, owner_id, owner_type, created_at, updated_at) VALUES (?, ?, ?, 'application', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP)",
    )
    .bind(&body.code)
    .bind(&allowed_parent_types_json)
    .bind(&application_id)
    .execute(&db)
    .await
    {
        return AppError::InternalError(format!("Database error: {}", e)).into_response();
    }
    // fdd-end fdd-resource-group-feature-type-management-flow-create-type:ph-1:inst-db-insert-type
    // fdd-end fdd-resource-group-feature-type-management-flow-create-type:ph-2:inst-set-owner-type
    // fdd-end fdd-resource-group-feature-type-management-flow-create-type:ph-2:inst-set-owner

    // fdd-begin fdd-resource-group-feature-type-management-flow-create-type:ph-1:inst-db-select-created
    let type_record = match sqlx::query_as::<_, (String, String, String, String, String, String)>(
        "SELECT code, allowed_parent_types, owner_id, owner_type, strftime('%Y-%m-%dT%H:%M:%SZ', created_at) as created_at, strftime('%Y-%m-%dT%H:%M:%SZ', updated_at) as updated_at FROM resource_group_types WHERE code = ?",
    )
    .bind(&body.code)
    .fetch_one(&db)
    .await
    {
        Ok(record) => record,
        Err(e) => {
            return AppError::InternalError(format!("Database error: {}", e)).into_response();
        }
    };

    let allowed_parent_types: Vec<String> = serde_json::from_str(&type_record.1)
        .unwrap_or_default();

    let created_type = ResourceGroupType {
        code: type_record.0,
        allowed_parent_types,
        owner_id: type_record.2,
        owner_type: type_record.3,
        created_at: match parse_rfc3339_timestamp(&type_record.4) {
            Ok(dt) => dt,
            Err(e) => return (*e).into_response(),
        },
        updated_at: match parse_rfc3339_timestamp(&type_record.5) {
            Ok(dt) => dt,
            Err(e) => return (*e).into_response(),
        },
    };
    // fdd-end fdd-resource-group-feature-type-management-flow-create-type:ph-1:inst-db-select-created

    // fdd-begin fdd-resource-group-feature-type-management-flow-create-type:ph-1:inst-return-created
    let response: TypeResponse = created_type.into();
    (
        StatusCode::CREATED,
        [(header::LOCATION, format!("/types/{}", response.code))],
        Json(response),
    )
        .into_response()
    // fdd-end fdd-resource-group-feature-type-management-flow-create-type:ph-1:inst-return-created
}
// fdd-end fdd-resource-group-feature-type-management-flow-create-type:ph-1:inst-extract-body
// fdd-end fdd-resource-group-feature-type-management-req-create-type:ph-1:inst-extract-body

/// Get a resource group type by code.
///
/// # Parameters
///
/// - `code`: Type code (path parameter)
///
/// # Response
///
/// Returns `200 OK` with type data on success.
/// Returns `404 Not Found` if type does not exist.
///
/// # Errors
///
/// - `404 Not Found`: Type code does not exist
/// - `500 Internal Server Error`: Database errors
// @fdd-flow:fdd-resource-group-feature-type-management-flow-get-type:ph-1
// @fdd-req:fdd-resource-group-feature-type-management-req-get-type:ph-1
// fdd-begin fdd-resource-group-feature-type-management-req-get-type:ph-1:inst-extract-code
// fdd-begin fdd-resource-group-feature-type-management-flow-get-type:ph-1:inst-extract-code
pub async fn get_type(
    State(db): State<SqlitePool>,
    Path(code): Path<String>,
) -> impl IntoResponse {
    // fdd-begin fdd-resource-group-feature-type-management-flow-get-type:ph-1:inst-db-select-type
    let type_record = match sqlx::query_as::<_, (String, String, String, String, String, String)>(
        "SELECT code, allowed_parent_types, owner_id, owner_type, strftime('%Y-%m-%dT%H:%M:%SZ', created_at) as created_at, strftime('%Y-%m-%dT%H:%M:%SZ', updated_at) as updated_at FROM resource_group_types WHERE code = ?",
    )
    .bind(&code)
    .fetch_optional(&db)
    .await
    {
        Ok(record) => record,
        Err(e) => {
            return AppError::InternalError(format!("Database error: {}", e)).into_response();
        }
    };

    // fdd-begin fdd-resource-group-feature-type-management-flow-get-type:ph-1:inst-check-found
    let type_record = match type_record {
        Some(record) => record,
        None => {
            return ProblemDetails::new(
                "https://example.com/probs/not-found".to_string(),
                "Not Found".to_string(),
                StatusCode::NOT_FOUND,
                format!("Type not found: {}", code),
            )
            .with_instance(format!("/types/{}", code))
            .into_response();
        }
    };
    // fdd-end fdd-resource-group-feature-type-management-flow-get-type:ph-1:inst-check-found
    // fdd-end fdd-resource-group-feature-type-management-flow-get-type:ph-1:inst-db-select-type

    // fdd-begin fdd-resource-group-feature-type-management-flow-get-type:ph-1:inst-return-type
    let allowed_parent_types: Vec<String> = serde_json::from_str(&type_record.1)
        .unwrap_or_default();

    let resource_type = ResourceGroupType {
        code: type_record.0,
        allowed_parent_types,
        owner_id: type_record.2,
        owner_type: type_record.3,
        created_at: match parse_rfc3339_timestamp(&type_record.4) {
            Ok(dt) => dt,
            Err(e) => return (*e).into_response(),
        },
        updated_at: match parse_rfc3339_timestamp(&type_record.5) {
            Ok(dt) => dt,
            Err(e) => return (*e).into_response(),
        },
    };

    let response: TypeResponse = resource_type.into();
    (StatusCode::OK, Json(response)).into_response()
    // fdd-end fdd-resource-group-feature-type-management-flow-get-type:ph-1:inst-return-type
}
// fdd-end fdd-resource-group-feature-type-management-flow-get-type:ph-1:inst-extract-code
// fdd-end fdd-resource-group-feature-type-management-req-get-type:ph-1:inst-extract-code

/// Update a resource group type.
///
/// # Parameters
///
/// - `code`: Type code (path parameter)
///
/// # Request
///
/// Accepts a JSON body with:
/// - `allowed_parent_types`: Optional array of allowed parent type codes
///
/// # Response
///
/// Returns `200 OK` with updated type data on success.
/// Returns `404 Not Found` if type does not exist.
/// Returns `403 Forbidden` if caller is not the type owner.
///
/// # Errors
///
/// - `400 Bad Request`: Invalid parent type codes
/// - `403 Forbidden`: Caller is not the type owner
/// - `404 Not Found`: Type code does not exist
/// - `401 Unauthorized`: Missing or invalid bearer token
/// - `500 Internal Server Error`: Database errors
// @fdd-flow:fdd-resource-group-feature-type-management-flow-update-type:ph-1
// @fdd-flow:fdd-resource-group-feature-type-management-flow-update-type:ph-2
// @fdd-req:fdd-resource-group-feature-type-management-req-update-type:ph-1
// @fdd-req:fdd-resource-group-feature-type-management-req-update-type:ph-2
// @fdd-algo:fdd-resource-group-feature-type-management-algo-check-ownership:ph-2
// @fdd-algo:fdd-resource-group-feature-type-management-algo-validate-parent-types:ph-2
// fdd-begin fdd-resource-group-feature-type-management-req-update-type:ph-1:inst-extract-params
// fdd-begin fdd-resource-group-feature-type-management-flow-update-type:ph-1:inst-extract-params
pub async fn update_type(
    State(db): State<SqlitePool>,
    Path(code): Path<String>,
    ApplicationId(application_id): ApplicationId,
    Json(body): Json<UpdateTypeRequest>,
) -> impl IntoResponse {
    // Authentication handled by ApplicationId extractor

    // fdd-begin fdd-resource-group-feature-type-management-flow-update-type:ph-1:inst-db-select-type
    let type_record = match sqlx::query_as::<_, (String, String, String, String, String, String)>(
        "SELECT code, allowed_parent_types, owner_id, owner_type, strftime('%Y-%m-%dT%H:%M:%SZ', created_at) as created_at, strftime('%Y-%m-%dT%H:%M:%SZ', updated_at) as updated_at FROM resource_group_types WHERE code = ?",
    )
    .bind(&code)
    .fetch_optional(&db)
    .await
    {
        Ok(record) => record,
        Err(e) => {
            return AppError::InternalError(format!("Database error: {}", e)).into_response();
        }
    };

    // fdd-begin fdd-resource-group-feature-type-management-flow-update-type:ph-1:inst-check-found
    let type_record = match type_record {
        Some(record) => record,
        None => {
            return ProblemDetails::new(
                "https://example.com/probs/not-found".to_string(),
                "Not Found".to_string(),
                StatusCode::NOT_FOUND,
                format!("Type not found: {}", code),
            )
            .with_instance(format!("/types/{}", code))
            .into_response();
        }
    };
    // fdd-end fdd-resource-group-feature-type-management-flow-update-type:ph-1:inst-check-found
    // fdd-end fdd-resource-group-feature-type-management-flow-update-type:ph-1:inst-db-select-type

    // fdd-begin fdd-resource-group-feature-type-management-algo-check-ownership:ph-2:inst-check-match
    // fdd-begin fdd-resource-group-feature-type-management-flow-update-type:ph-2:inst-check-owner
    let is_owner = match check_type_ownership(&db, &code, &application_id).await {
        Ok(owner) => owner,
        Err(e) => {
            return AppError::InternalError(format!("Database error: {}", e)).into_response();
        }
    };
    if !is_owner {
        return ProblemDetails::new(
            "https://example.com/probs/forbidden".to_string(),
            "Forbidden".to_string(),
            StatusCode::FORBIDDEN,
            "Only type owner can modify type".to_string(),
        )
        .with_instance(format!("/types/{}", code))
        .into_response();
    }
    // fdd-end fdd-resource-group-feature-type-management-flow-update-type:ph-2:inst-check-owner
    // fdd-end fdd-resource-group-feature-type-management-algo-check-ownership:ph-2:inst-check-match

    // fdd-begin fdd-resource-group-feature-type-management-flow-update-type:ph-2:inst-check-parent-types
    if let Some(ref allowed_parent_types) = body.allowed_parent_types {
        // fdd-begin fdd-resource-group-feature-type-management-flow-update-type:ph-2:inst-for-each-parent
        if let Err(e) = validate_parent_types(&db, allowed_parent_types).await {
            return e.into_response();
        }
        // fdd-end fdd-resource-group-feature-type-management-flow-update-type:ph-2:inst-for-each-parent
    }
    // fdd-end fdd-resource-group-feature-type-management-flow-update-type:ph-2:inst-check-parent-types

    // fdd-begin fdd-resource-group-feature-type-management-flow-update-type:ph-1:inst-db-update-type
    let allowed_parent_types_json = if let Some(ref allowed_parent_types) = body.allowed_parent_types {
        match serde_json::to_string(allowed_parent_types) {
            Ok(json) => json,
            Err(e) => {
                return AppError::InternalError(format!("Failed to serialize parent types: {}", e))
                    .into_response();
            }
        }
    } else {
        type_record.1.clone()
    };

    if let Err(e) = sqlx::query(
        "UPDATE resource_group_types SET allowed_parent_types = ?, updated_at = CURRENT_TIMESTAMP WHERE code = ?",
    )
    .bind(&allowed_parent_types_json)
    .bind(&code)
    .execute(&db)
    .await
    {
        return AppError::InternalError(format!("Database error: {}", e)).into_response();
    }
    // fdd-end fdd-resource-group-feature-type-management-flow-update-type:ph-1:inst-db-update-type

    // fdd-begin fdd-resource-group-feature-type-management-flow-update-type:ph-1:inst-db-select-updated
    let updated_record = match sqlx::query_as::<_, (String, String, String, String, String, String)>(
        "SELECT code, allowed_parent_types, owner_id, owner_type, strftime('%Y-%m-%dT%H:%M:%SZ', created_at) as created_at, strftime('%Y-%m-%dT%H:%M:%SZ', updated_at) as updated_at FROM resource_group_types WHERE code = ?",
    )
    .bind(&code)
    .fetch_one(&db)
    .await
    {
        Ok(record) => record,
        Err(e) => {
            return AppError::InternalError(format!("Database error: {}", e)).into_response();
        }
    };

    let allowed_parent_types: Vec<String> = serde_json::from_str(&updated_record.1)
        .unwrap_or_default();

    let updated_type = ResourceGroupType {
        code: updated_record.0,
        allowed_parent_types,
        owner_id: updated_record.2,
        owner_type: updated_record.3,
        created_at: match parse_rfc3339_timestamp(&updated_record.4) {
            Ok(dt) => dt,
            Err(e) => return (*e).into_response(),
        },
        updated_at: match parse_rfc3339_timestamp(&updated_record.5) {
            Ok(dt) => dt,
            Err(e) => return (*e).into_response(),
        },
    };
    // fdd-end fdd-resource-group-feature-type-management-flow-update-type:ph-1:inst-db-select-updated

    // fdd-begin fdd-resource-group-feature-type-management-flow-update-type:ph-1:inst-return-updated
    let response: TypeResponse = updated_type.into();
    (StatusCode::OK, Json(response)).into_response()
    // fdd-end fdd-resource-group-feature-type-management-flow-update-type:ph-1:inst-return-updated
}
// fdd-end fdd-resource-group-feature-type-management-flow-update-type:ph-1:inst-extract-params
// fdd-end fdd-resource-group-feature-type-management-req-update-type:ph-1:inst-extract-params

/// Delete a resource group type.
///
/// # Parameters
///
/// - `code`: Type code (path parameter)
///
/// # Response
///
/// Returns `204 No Content` on successful deletion.
/// Returns `404 Not Found` if type does not exist.
/// Returns `403 Forbidden` if caller is not the type owner.
/// Returns `409 Conflict` if type is in use by existing groups.
///
/// # Errors
///
/// - `403 Forbidden`: Caller is not the type owner
/// - `404 Not Found`: Type code does not exist
/// - `409 Conflict`: Type is in use by existing groups
/// - `401 Unauthorized`: Missing or invalid bearer token
/// - `500 Internal Server Error`: Database errors
// @fdd-flow:fdd-resource-group-feature-type-management-flow-delete-type:ph-1
// @fdd-flow:fdd-resource-group-feature-type-management-flow-delete-type:ph-2
// @fdd-req:fdd-resource-group-feature-type-management-req-delete-type:ph-1
// @fdd-req:fdd-resource-group-feature-type-management-req-delete-type:ph-2
// @fdd-algo:fdd-resource-group-feature-type-management-algo-check-ownership:ph-2
// @fdd-algo:fdd-resource-group-feature-type-management-algo-check-type-in-use:ph-1
// fdd-begin fdd-resource-group-feature-type-management-req-delete-type:ph-1:inst-extract-code
// fdd-begin fdd-resource-group-feature-type-management-flow-delete-type:ph-1:inst-extract-code
pub async fn delete_type(
    State(db): State<SqlitePool>,
    Path(code): Path<String>,
    ApplicationId(application_id): ApplicationId,
) -> impl IntoResponse {
    // Authentication handled by ApplicationId extractor

    // fdd-begin fdd-resource-group-feature-type-management-flow-delete-type:ph-1:inst-db-select-type
    let type_record = match sqlx::query_as::<_, (String, String, String, String, String, String)>(
        "SELECT code, allowed_parent_types, owner_id, owner_type, strftime('%Y-%m-%dT%H:%M:%SZ', created_at) as created_at, strftime('%Y-%m-%dT%H:%M:%SZ', updated_at) as updated_at FROM resource_group_types WHERE code = ?",
    )
    .bind(&code)
    .fetch_optional(&db)
    .await
    {
        Ok(record) => record,
        Err(e) => {
            return AppError::InternalError(format!("Database error: {}", e)).into_response();
        }
    };

    // fdd-begin fdd-resource-group-feature-type-management-flow-delete-type:ph-1:inst-check-found
    let _type_record = match type_record {
        Some(record) => record,
        None => {
            return ProblemDetails::new(
                "https://example.com/probs/not-found".to_string(),
                "Not Found".to_string(),
                StatusCode::NOT_FOUND,
                format!("Type not found: {}", code),
            )
            .with_instance(format!("/types/{}", code))
            .into_response();
        }
    };
    // fdd-end fdd-resource-group-feature-type-management-flow-delete-type:ph-1:inst-check-found
    // fdd-end fdd-resource-group-feature-type-management-flow-delete-type:ph-1:inst-db-select-type

    // fdd-begin fdd-resource-group-feature-type-management-algo-check-ownership:ph-2:inst-check-match
    // fdd-begin fdd-resource-group-feature-type-management-flow-delete-type:ph-2:inst-check-owner
    let is_owner = match check_type_ownership(&db, &code, &application_id).await {
        Ok(owner) => owner,
        Err(e) => {
            return AppError::InternalError(format!("Database error: {}", e)).into_response();
        }
    };
    if !is_owner {
        return ProblemDetails::new(
            "https://example.com/probs/forbidden".to_string(),
            "Forbidden".to_string(),
            StatusCode::FORBIDDEN,
            "Only type owner can delete type".to_string(),
        )
        .with_instance(format!("/types/{}", code))
        .into_response();
    }
    // fdd-end fdd-resource-group-feature-type-management-flow-delete-type:ph-2:inst-check-owner
    // fdd-end fdd-resource-group-feature-type-management-algo-check-ownership:ph-2:inst-check-match

    // fdd-begin fdd-resource-group-feature-type-management-algo-check-type-in-use:ph-1:inst-db-count-groups
    // fdd-begin fdd-resource-group-feature-type-management-flow-delete-type:ph-1:inst-db-check-groups-exist
    // fdd-begin fdd-resource-group-feature-type-management-flow-delete-type:ph-1:inst-check-groups-exist
    let in_use = match check_type_in_use(&db, &code).await {
        Ok(used) => used,
        Err(e) => {
            return AppError::InternalError(format!("Database error: {}", e)).into_response();
        }
    };
    if in_use {
        return ProblemDetails::new(
            "https://example.com/probs/type-in-use".to_string(),
            "Type In Use".to_string(),
            StatusCode::CONFLICT,
            "Cannot delete type: groups of this type exist".to_string(),
        )
        .with_instance(format!("/types/{}", code))
        .into_response();
    }
    // fdd-end fdd-resource-group-feature-type-management-flow-delete-type:ph-1:inst-check-groups-exist
    // fdd-end fdd-resource-group-feature-type-management-flow-delete-type:ph-1:inst-db-check-groups-exist
    // fdd-end fdd-resource-group-feature-type-management-algo-check-type-in-use:ph-1:inst-db-count-groups

    // fdd-begin fdd-resource-group-feature-type-management-flow-delete-type:ph-1:inst-db-delete-type
    if let Err(e) = sqlx::query("DELETE FROM resource_group_types WHERE code = ?")
        .bind(&code)
        .execute(&db)
        .await
    {
        return AppError::InternalError(format!("Database error: {}", e)).into_response();
    }
    // fdd-end fdd-resource-group-feature-type-management-flow-delete-type:ph-1:inst-db-delete-type

    // fdd-begin fdd-resource-group-feature-type-management-flow-delete-type:ph-1:inst-return-deleted
    StatusCode::NO_CONTENT.into_response()
    // fdd-end fdd-resource-group-feature-type-management-flow-delete-type:ph-1:inst-return-deleted
}
// fdd-end fdd-resource-group-feature-type-management-flow-delete-type:ph-1:inst-extract-code
// fdd-end fdd-resource-group-feature-type-management-req-delete-type:ph-1:inst-extract-code

/// List all resource group types.
///
/// # Response
///
/// Returns `200 OK` with an array of all resource group types, ordered by code.
///
/// # Errors
///
/// - `500 Internal Server Error`: Database errors
// @fdd-flow:fdd-resource-group-feature-type-management-flow-list-types:ph-1
// @fdd-req:fdd-resource-group-feature-type-management-req-list-types:ph-1
// fdd-begin fdd-resource-group-feature-type-management-req-list-types:ph-1:inst-process-list
// fdd-begin fdd-resource-group-feature-type-management-flow-list-types:ph-1:inst-process-list
pub async fn list_types(State(db): State<SqlitePool>) -> impl IntoResponse {
    // fdd-begin fdd-resource-group-feature-type-management-flow-list-types:ph-1:inst-db-select-all
    let type_records = match sqlx::query_as::<_, (String, String, String, String, String, String)>(
        "SELECT code, allowed_parent_types, owner_id, owner_type, strftime('%Y-%m-%dT%H:%M:%SZ', created_at) as created_at, strftime('%Y-%m-%dT%H:%M:%SZ', updated_at) as updated_at FROM resource_group_types ORDER BY code",
    )
    .fetch_all(&db)
    .await
    {
        Ok(records) => records,
        Err(e) => {
            return AppError::InternalError(format!("Database error: {}", e)).into_response();
        }
    };
    // fdd-end fdd-resource-group-feature-type-management-flow-list-types:ph-1:inst-db-select-all

    // fdd-begin fdd-resource-group-feature-type-management-flow-list-types:ph-1:inst-return-list
    let types: Result<Vec<TypeResponse>, ProblemDetails> = type_records
        .into_iter()
        .map(|record| {
            let allowed_parent_types: Vec<String> = serde_json::from_str(&record.1)
                .unwrap_or_default();

            let created_at = parse_rfc3339_timestamp(&record.4)?;
            let updated_at = parse_rfc3339_timestamp(&record.5)?;

            Ok(ResourceGroupType {
                code: record.0,
                allowed_parent_types,
                owner_id: record.2,
                owner_type: record.3,
                created_at,
                updated_at,
            }
            .into())
        })
        .collect();

    let types = match types {
        Ok(types) => types,
        Err(e) => return e.into_response(),
    };

    (StatusCode::OK, Json(types)).into_response()
    // fdd-end fdd-resource-group-feature-type-management-flow-list-types:ph-1:inst-return-list
}
// fdd-end fdd-resource-group-feature-type-management-flow-list-types:ph-1:inst-process-list
// fdd-end fdd-resource-group-feature-type-management-req-list-types:ph-1:inst-process-list
// fdd-end fdd-resource-group-feature-type-management-flow-list-types:ph-1:inst-receive-request
// fdd-end fdd-resource-group-feature-type-management-flow-delete-type:ph-1:inst-receive-request
// fdd-end fdd-resource-group-feature-type-management-flow-update-type:ph-1:inst-receive-request
// fdd-end fdd-resource-group-feature-type-management-flow-get-type:ph-1:inst-receive-request
// fdd-end fdd-resource-group-feature-type-management-flow-create-type:ph-1:inst-receive-request

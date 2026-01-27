// Handlers for type management endpoints

use axum::{
    extract::{Path, State},
    http::{header, StatusCode},
    response::IntoResponse,
};
use sqlx::SqlitePool;

use crate::api::extractors::ApplicationId;
use crate::api::validation::ValidatedJson;
use crate::domain::ResourceGroupType;
use crate::error::{AppError, ProblemDetails};
use crate::types::{CreateTypeRequest, TypeResponse, UpdateTypeRequest};
use crate::types::validation::{
    check_type_code_exists, check_type_in_use, check_type_ownership, validate_parent_types,
    validate_type_code_format,
};

/// Create a new resource group type
pub async fn create_type(
    State(db): State<SqlitePool>,
    ApplicationId(application_id): ApplicationId,
    ValidatedJson(req): ValidatedJson<CreateTypeRequest>,
) -> impl IntoResponse {

    // Validate type code format
    if let Err(e) = validate_type_code_format(&req.code) {
        return e.into_response();
    }

    // Check if type code already exists (case-insensitive)
    match check_type_code_exists(&db, &req.code).await {
        Ok(true) => {
            return ProblemDetails::new(
                "https://example.com/probs/type-already-exists".to_string(),
                "Type Already Exists".to_string(),
                StatusCode::CONFLICT,
                format!("Type code already exists: {}", req.code),
            )
            .into_response();
        }
        Ok(false) => {}
        Err(e) => {
            return ProblemDetails::new(
                "https://example.com/probs/internal-error".to_string(),
                "Internal Server Error".to_string(),
                StatusCode::INTERNAL_SERVER_ERROR,
                format!("Database error: {}", e),
            )
            .into_response();
        }
    }

    // Validate parent types exist
    if !req.allowed_parent_types.is_empty() {
        if let Err(e) = validate_parent_types(&db, &req.allowed_parent_types).await {
            return e.into_response();
        }
    }

    // Insert type into database
    let allowed_parent_types_json = match serde_json::to_string(&req.allowed_parent_types) {
        Ok(json) => json,
        Err(e) => {
            return ProblemDetails::new(
                "https://example.com/probs/internal-error".to_string(),
                "Internal Server Error".to_string(),
                StatusCode::INTERNAL_SERVER_ERROR,
                format!("Failed to serialize parent types: {}", e),
            )
            .into_response();
        }
    };

    // Insert the type
    let insert_result = sqlx::query(
        "INSERT INTO resource_group_types (code, allowed_parent_types, owner_id, owner_type, created_at, updated_at) 
         VALUES (?, ?, ?, 'application', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP)"
    )
    .bind(&req.code)
    .bind(&allowed_parent_types_json)
    .bind(&application_id)
    .execute(&db)
    .await;

    match insert_result {
        Err(e) => {
            return ProblemDetails::new(
                "https://example.com/probs/internal-error".to_string(),
                "Internal Server Error".to_string(),
                StatusCode::INTERNAL_SERVER_ERROR,
                format!("Database error: {}", e),
            )
            .into_response();
        }
        Ok(_) => {}
    }

    // Fetch the created type
    let result = sqlx::query_as::<_, (String, String, String, String, chrono::DateTime<chrono::Utc>, chrono::DateTime<chrono::Utc>)>(
        "SELECT code, allowed_parent_types, owner_id, owner_type, created_at, updated_at 
         FROM resource_group_types WHERE code = ?"
    )
    .bind(&req.code)
    .fetch_optional(&db)
    .await;

    let (code, allowed_parent_types_json, owner_id, owner_type, created_at, updated_at) = match result {
        Ok(Some(row)) => row,
        Ok(None) => {
            return ProblemDetails::new(
                "https://example.com/probs/internal-error".to_string(),
                "Internal Server Error".to_string(),
                StatusCode::INTERNAL_SERVER_ERROR,
                "Failed to retrieve created type".to_string(),
            )
            .into_response();
        }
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

    let allowed_parent_types: Vec<String> = serde_json::from_str(&allowed_parent_types_json)
        .unwrap_or_default();

    let type_entity = ResourceGroupType {
        code,
        allowed_parent_types,
        owner_id,
        owner_type,
        created_at,
        updated_at,
    };

    let response: TypeResponse = type_entity.into();
    let location = format!("/types/{}", response.code);

    (
        StatusCode::CREATED,
        [(header::LOCATION, location)],
        axum::Json(response),
    )
        .into_response()
}

/// Get a resource group type by code
pub async fn get_type(
    State(db): State<SqlitePool>,
    Path(code): Path<String>,
) -> impl IntoResponse {
    let result = sqlx::query_as::<_, (String, String, String, String, chrono::DateTime<chrono::Utc>, chrono::DateTime<chrono::Utc>)>(
        "SELECT code, allowed_parent_types, owner_id, owner_type, created_at, updated_at 
         FROM resource_group_types WHERE code = ?"
    )
    .bind(&code)
    .fetch_optional(&db)
    .await;

    let (code, allowed_parent_types_json, owner_id, owner_type, created_at, updated_at) = match result {
        Ok(Some(row)) => row,
        Ok(None) => {
            return AppError::NotFound(format!("Type not found: {}", code)).into_response();
        }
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

    let allowed_parent_types: Vec<String> = serde_json::from_str(&allowed_parent_types_json)
        .unwrap_or_default();

    let type_entity = ResourceGroupType {
        code,
        allowed_parent_types,
        owner_id,
        owner_type,
        created_at,
        updated_at,
    };

    let response: TypeResponse = type_entity.into();
    (StatusCode::OK, axum::Json(response)).into_response()
}

/// Update a resource group type
pub async fn update_type(
    State(db): State<SqlitePool>,
    ApplicationId(application_id): ApplicationId,
    Path(code): Path<String>,
    ValidatedJson(req): ValidatedJson<UpdateTypeRequest>,
) -> impl IntoResponse {

    // Check if type exists
    let type_exists = match sqlx::query_scalar::<_, i64>(
        "SELECT COUNT(*) FROM resource_group_types WHERE code = ?"
    )
    .bind(&code)
    .fetch_one(&db)
    .await
    {
        Ok(count) => count,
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

    if type_exists == 0 {
        return AppError::NotFound(format!("Type not found: {}", code)).into_response();
    }

    // Check ownership
    match check_type_ownership(&db, &code, &application_id).await {
        Ok(false) => {
            return AppError::Forbidden(
                "You do not have permission to update this type".to_string(),
            )
            .into_response();
        }
        Ok(true) => {}
        Err(e) => {
            return ProblemDetails::new(
                "https://example.com/probs/internal-error".to_string(),
                "Internal Server Error".to_string(),
                StatusCode::INTERNAL_SERVER_ERROR,
                format!("Database error: {}", e),
            )
            .into_response();
        }
    }

    // Validate parent types if provided
    if let Some(ref parent_types) = req.allowed_parent_types {
        if !parent_types.is_empty() {
            if let Err(e) = validate_parent_types(&db, parent_types).await {
                return e.into_response();
            }
        }
    }

    // Update type
    let allowed_parent_types_json = if let Some(ref parent_types) = req.allowed_parent_types {
        match serde_json::to_string(parent_types) {
            Ok(json) => json,
            Err(e) => {
                return ProblemDetails::new(
                    "https://example.com/probs/internal-error".to_string(),
                    "Internal Server Error".to_string(),
                    StatusCode::INTERNAL_SERVER_ERROR,
                    format!("Failed to serialize parent types: {}", e),
                )
                .into_response();
            }
        }
    } else {
        // Keep existing parent types
        match sqlx::query_scalar::<_, String>(
            "SELECT allowed_parent_types FROM resource_group_types WHERE code = ?"
        )
        .bind(&code)
        .fetch_one(&db)
        .await
        {
            Ok(existing) => existing,
            Err(e) => {
                return ProblemDetails::new(
                    "https://example.com/probs/internal-error".to_string(),
                    "Internal Server Error".to_string(),
                    StatusCode::INTERNAL_SERVER_ERROR,
                    format!("Database error: {}", e),
                )
                .into_response();
            }
        }
    };

    // Update the type
    let update_result = sqlx::query(
        "UPDATE resource_group_types 
         SET allowed_parent_types = ?, updated_at = CURRENT_TIMESTAMP
         WHERE code = ?"
    )
    .bind(&allowed_parent_types_json)
    .bind(&code)
    .execute(&db)
    .await;

    match update_result {
        Err(e) => {
            return ProblemDetails::new(
                "https://example.com/probs/internal-error".to_string(),
                "Internal Server Error".to_string(),
                StatusCode::INTERNAL_SERVER_ERROR,
                format!("Database error: {}", e),
            )
            .into_response();
        }
        Ok(_) => {}
    }

    // Fetch the updated type
    let result = sqlx::query_as::<_, (String, String, String, String, chrono::DateTime<chrono::Utc>, chrono::DateTime<chrono::Utc>)>(
        "SELECT code, allowed_parent_types, owner_id, owner_type, created_at, updated_at 
         FROM resource_group_types WHERE code = ?"
    )
    .bind(&code)
    .fetch_optional(&db)
    .await;

    let (code, allowed_parent_types_json, owner_id, owner_type, created_at, updated_at) = match result {
        Ok(Some(row)) => row,
        Ok(None) => {
            return ProblemDetails::new(
                "https://example.com/probs/internal-error".to_string(),
                "Internal Server Error".to_string(),
                StatusCode::INTERNAL_SERVER_ERROR,
                "Failed to update type".to_string(),
            )
            .into_response();
        }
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

    let allowed_parent_types: Vec<String> = serde_json::from_str(&allowed_parent_types_json)
        .unwrap_or_default();

    let type_entity = ResourceGroupType {
        code,
        allowed_parent_types,
        owner_id,
        owner_type,
        created_at,
        updated_at,
    };

    let response: TypeResponse = type_entity.into();
    (StatusCode::OK, axum::Json(response)).into_response()
}

/// Delete a resource group type
pub async fn delete_type(
    State(db): State<SqlitePool>,
    ApplicationId(application_id): ApplicationId,
    Path(code): Path<String>,
) -> impl IntoResponse {

    // Check if type exists
    let type_exists = match sqlx::query_scalar::<_, i64>(
        "SELECT COUNT(*) FROM resource_group_types WHERE code = ?"
    )
    .bind(&code)
    .fetch_one(&db)
    .await
    {
        Ok(count) => count,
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

    if type_exists == 0 {
        return AppError::NotFound(format!("Type not found: {}", code)).into_response();
    }

    // Check ownership
    match check_type_ownership(&db, &code, &application_id).await {
        Ok(false) => {
            return AppError::Forbidden(
                "You do not have permission to delete this type".to_string(),
            )
            .into_response();
        }
        Ok(true) => {}
        Err(e) => {
            return ProblemDetails::new(
                "https://example.com/probs/internal-error".to_string(),
                "Internal Server Error".to_string(),
                StatusCode::INTERNAL_SERVER_ERROR,
                format!("Database error: {}", e),
            )
            .into_response();
        }
    }

    // Check if type is in use
    match check_type_in_use(&db, &code).await {
        Ok(true) => {
            return ProblemDetails::new(
                "https://example.com/probs/type-in-use".to_string(),
                "Type In Use".to_string(),
                StatusCode::CONFLICT,
                format!("Cannot delete type '{}' because it is in use by resource groups", code),
            )
            .into_response();
        }
        Ok(false) => {}
        Err(e) => {
            return ProblemDetails::new(
                "https://example.com/probs/internal-error".to_string(),
                "Internal Server Error".to_string(),
                StatusCode::INTERNAL_SERVER_ERROR,
                format!("Database error: {}", e),
            )
            .into_response();
        }
    }

    // Delete type
    let deleted = match sqlx::query("DELETE FROM resource_group_types WHERE code = ?")
        .bind(&code)
        .execute(&db)
        .await
    {
        Ok(result) => result,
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

    if deleted.rows_affected() == 0 {
        return AppError::NotFound(format!("Type not found: {}", code)).into_response();
    }

    (StatusCode::NO_CONTENT, ()).into_response()
}

/// List all resource group types
pub async fn list_types(State(db): State<SqlitePool>) -> impl IntoResponse {
    let result = sqlx::query_as::<_, (String, String, String, String, chrono::DateTime<chrono::Utc>, chrono::DateTime<chrono::Utc>)>(
        "SELECT code, allowed_parent_types, owner_id, owner_type, created_at, updated_at 
         FROM resource_group_types 
         ORDER BY code"
    )
    .fetch_all(&db)
    .await;

    let rows = match result {
        Ok(rows) => rows,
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

    let types: Vec<TypeResponse> = rows
        .into_iter()
        .map(|(code, allowed_parent_types_json, owner_id, owner_type, created_at, updated_at)| {
            let allowed_parent_types: Vec<String> = serde_json::from_str(&allowed_parent_types_json)
                .unwrap_or_default();
            let type_entity = ResourceGroupType {
                code,
                allowed_parent_types,
                owner_id,
                owner_type,
                created_at,
                updated_at,
            };
            type_entity.into()
        })
        .collect();

    (StatusCode::OK, axum::Json(types)).into_response()
}

// @fdd-algo:fdd-resource-group-feature-rest-api-foundation-algo-format-problem-details:ph-3
// @fdd-req:fdd-resource-group-feature-rest-api-foundation-req-error-formatting:ph-3
// fdd-begin fdd-resource-group-feature-rest-api-foundation-algo-format-problem-details:ph-3:inst-init-object
// fdd-begin fdd-resource-group-feature-rest-api-foundation-req-error-formatting:ph-3:inst-format-error
use axum::{
    http::StatusCode,
    response::{IntoResponse, Response},
};
use serde::{Deserialize, Serialize};
use serde_json::json;

/// RFC-9457 Problem Details error response
#[derive(Debug, Serialize, Deserialize)]
pub struct ProblemDetails {
    #[serde(rename = "type")]
    pub error_type: String,
    pub title: String,
    pub status: u16,
    pub detail: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub instance: Option<String>,
    #[serde(flatten, skip_serializing_if = "Option::is_none")]
    pub extensions: Option<serde_json::Value>,
}

impl ProblemDetails {
    pub fn new(error_type: String, title: String, status: StatusCode, detail: String) -> Self {
        Self {
            error_type,
            title,
            status: status.as_u16(),
            detail,
            instance: None,
            extensions: None,
        }
    }

    pub fn with_instance(mut self, instance: String) -> Self {
        self.instance = Some(instance);
        self
    }

    pub fn with_extensions(mut self, extensions: serde_json::Value) -> Self {
        self.extensions = Some(extensions);
        self
    }
}

impl IntoResponse for ProblemDetails {
    fn into_response(self) -> Response {
        let body = serde_json::to_string(&self).unwrap_or_else(|_| {
            json!({
                "type": "https://example.com/probs/internal-error",
                "title": "Internal Server Error",
                "status": 500,
                "detail": "Failed to serialize error response"
            })
            .to_string()
        });

        (
            StatusCode::from_u16(self.status).unwrap_or(StatusCode::INTERNAL_SERVER_ERROR),
            [("content-type", "application/problem+json")],
            body,
        )
            .into_response()
    }
}

impl IntoResponse for Box<ProblemDetails> {
    fn into_response(self) -> Response {
        (*self).into_response()
    }
}

impl From<Box<ProblemDetails>> for ProblemDetails {
    fn from(err: Box<ProblemDetails>) -> Self {
        *err
    }
}

/// Application error types
#[derive(Debug)]
pub enum AppError {
    ValidationError(String),
    Unauthorized(String),
    Forbidden(String),
    NotFound(String),
    InternalError(String),
}

impl IntoResponse for AppError {
    fn into_response(self) -> Response {
        match self {
            AppError::ValidationError(detail) => ProblemDetails::new(
                "https://example.com/probs/validation-error".to_string(),
                "Validation Error".to_string(),
                StatusCode::BAD_REQUEST,
                detail,
            )
            .into_response(),
            AppError::Unauthorized(detail) => ProblemDetails::new(
                "https://example.com/probs/unauthorized".to_string(),
                "Authentication Required".to_string(),
                StatusCode::UNAUTHORIZED,
                detail,
            )
            .into_response(),
            AppError::Forbidden(detail) => ProblemDetails::new(
                "https://example.com/probs/forbidden".to_string(),
                "Forbidden".to_string(),
                StatusCode::FORBIDDEN,
                detail,
            )
            .into_response(),
            AppError::NotFound(detail) => ProblemDetails::new(
                "https://example.com/probs/not-found".to_string(),
                "Not Found".to_string(),
                StatusCode::NOT_FOUND,
                detail,
            )
            .into_response(),
            AppError::InternalError(detail) => ProblemDetails::new(
                "https://example.com/probs/internal-error".to_string(),
                "Internal Server Error".to_string(),
                StatusCode::INTERNAL_SERVER_ERROR,
                detail,
            )
            .into_response(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_problem_details_creation() {
        let problem = ProblemDetails::new(
            "https://example.com/probs/validation-error".to_string(),
            "Validation Error".to_string(),
            StatusCode::BAD_REQUEST,
            "Test error".to_string(),
        );

        assert_eq!(problem.error_type, "https://example.com/probs/validation-error");
        assert_eq!(problem.title, "Validation Error");
        assert_eq!(problem.status, 400);
        assert_eq!(problem.detail, "Test error");
        assert_eq!(problem.instance, None);
    }

    #[test]
    fn test_problem_details_with_instance() {
        let problem = ProblemDetails::new(
            "https://example.com/probs/not-found".to_string(),
            "Not Found".to_string(),
            StatusCode::NOT_FOUND,
            "Resource not found".to_string(),
        )
        .with_instance("/types/invalid".to_string());

        assert_eq!(problem.instance, Some("/types/invalid".to_string()));
    }

    #[test]
    fn test_problem_details_with_extensions() {
        let extensions = json!({
            "errors": [
                {"field": "name", "message": "required"}
            ]
        });

        let problem = ProblemDetails::new(
            "https://example.com/probs/validation-error".to_string(),
            "Validation Error".to_string(),
            StatusCode::BAD_REQUEST,
            "Validation failed".to_string(),
        )
        .with_extensions(extensions.clone());

        assert_eq!(problem.extensions, Some(extensions));
    }

    #[tokio::test]
    async fn test_problem_details_into_response() {
        let problem = ProblemDetails::new(
            "https://example.com/probs/validation-error".to_string(),
            "Validation Error".to_string(),
            StatusCode::BAD_REQUEST,
            "Test error".to_string(),
        );

        let response = problem.into_response();
        assert_eq!(response.status(), StatusCode::BAD_REQUEST);

        let headers = response.headers();
        assert_eq!(
            headers.get("content-type"),
            Some(&axum::http::HeaderValue::from_static("application/problem+json"))
        );
    }

    #[tokio::test]
    async fn test_app_error_validation() {
        let error = AppError::ValidationError("Invalid input".to_string());
        let response = error.into_response();
        assert_eq!(response.status(), StatusCode::BAD_REQUEST);
    }

    #[tokio::test]
    async fn test_app_error_unauthorized() {
        let error = AppError::Unauthorized("Missing token".to_string());
        let response = error.into_response();
        assert_eq!(response.status(), StatusCode::UNAUTHORIZED);
    }

    #[tokio::test]
    async fn test_app_error_forbidden() {
        let error = AppError::Forbidden("Access denied".to_string());
        let response = error.into_response();
        assert_eq!(response.status(), StatusCode::FORBIDDEN);
    }

    #[tokio::test]
    async fn test_app_error_not_found() {
        let error = AppError::NotFound("Resource not found".to_string());
        let response = error.into_response();
        assert_eq!(response.status(), StatusCode::NOT_FOUND);
    }

    #[tokio::test]
    async fn test_app_error_internal() {
        let error = AppError::InternalError("Database error".to_string());
        let response = error.into_response();
        assert_eq!(response.status(), StatusCode::INTERNAL_SERVER_ERROR);
    }
}
// fdd-end fdd-resource-group-feature-rest-api-foundation-req-error-formatting:ph-3:inst-format-error
// fdd-end fdd-resource-group-feature-rest-api-foundation-algo-format-problem-details:ph-3:inst-init-object

// Custom extractors for API handlers

use axum::{
    async_trait,
    extract::FromRequestParts,
    http::request::Parts,
    response::{IntoResponse, Response},
};
use crate::error::AppError;

/// Extract application_id from request extensions (set by auth middleware)
pub struct ApplicationId(pub String);

#[async_trait]
impl<S> FromRequestParts<S> for ApplicationId
where
    S: Send + Sync,
{
    type Rejection = Response;

    async fn from_request_parts(parts: &mut Parts, _state: &S) -> Result<Self, Self::Rejection> {
        match parts.extensions.get::<String>() {
            Some(id) => Ok(ApplicationId(id.clone())),
            None => Err(AppError::Unauthorized("Missing authentication context".to_string()).into_response()),
        }
    }
}

// Request/Response DTOs for type management

pub mod validation;

use serde::{Deserialize, Serialize};

/// Request DTO for creating a resource group type
#[derive(Debug, Deserialize, Serialize)]
pub struct CreateTypeRequest {
    pub code: String,
    #[serde(default)]
    pub allowed_parent_types: Vec<String>,
}

/// Request DTO for updating a resource group type
#[derive(Debug, Deserialize, Serialize)]
pub struct UpdateTypeRequest {
    #[serde(default)]
    pub allowed_parent_types: Option<Vec<String>>,
}

/// Response DTO for resource group type
#[derive(Debug, Serialize)]
pub struct TypeResponse {
    pub code: String,
    pub allowed_parent_types: Vec<String>,
    pub owner_id: String,
    pub owner_type: String,
    pub created_at: String,
    pub updated_at: String,
}

impl From<crate::domain::ResourceGroupType> for TypeResponse {
    fn from(ty: crate::domain::ResourceGroupType) -> Self {
        Self {
            code: ty.code,
            allowed_parent_types: ty.allowed_parent_types,
            owner_id: ty.owner_id,
            owner_type: ty.owner_type,
            created_at: ty.created_at.to_rfc3339(),
            updated_at: ty.updated_at.to_rfc3339(),
        }
    }
}

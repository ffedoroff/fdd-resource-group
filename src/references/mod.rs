// Request/Response DTOs for reference management

pub mod validation;

use serde::{Deserialize, Serialize};

use crate::domain::ResourceGroupReference;

/// Request DTO for creating a reference
#[derive(Debug, Deserialize, Serialize)]
pub struct CreateReferenceRequest {
    pub external_resource_id: String,
    pub external_resource_type: String,
}

/// Response DTO for reference
#[derive(Debug, Serialize)]
pub struct ReferenceResponse {
    pub id: String,
    pub group_id: String,
    pub external_resource_id: String,
    pub external_resource_type: String,
    pub created_at: String,
}

impl From<ResourceGroupReference> for ReferenceResponse {
    fn from(reference: ResourceGroupReference) -> Self {
        Self {
            id: reference.id,
            group_id: reference.group_id,
            external_resource_id: reference.external_resource_id,
            external_resource_type: reference.external_resource_type,
            created_at: reference.created_at.to_rfc3339(),
        }
    }
}

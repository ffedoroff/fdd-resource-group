// Request/Response DTOs for group management

pub mod validation;

use serde::{Deserialize, Serialize};

use crate::domain::ResourceGroup;

/// Request DTO for creating a resource group
#[derive(Debug, Deserialize, Serialize)]
pub struct CreateGroupRequest {
    pub type_code: String,
    pub name: String,
    #[serde(default)]
    pub external_id: Option<String>,
    #[serde(default)]
    pub parent_id: Option<String>,
}

/// Request DTO for updating a resource group
#[derive(Debug, Deserialize, Serialize)]
pub struct UpdateGroupRequest {
    #[serde(default)]
    pub name: Option<String>,
    #[serde(default)]
    pub external_id: Option<String>,
    #[serde(default)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub parent_id: Option<String>, // Rejected if provided - parent changes require move endpoint
}

/// Response DTO for resource group
#[derive(Debug, Serialize)]
pub struct GroupResponse {
    pub id: String,
    pub type_code: String,
    pub name: String,
    pub external_id: Option<String>,
    pub parent_id: Option<String>,
    pub created_at: String,
    pub updated_at: String,
}

impl From<ResourceGroup> for GroupResponse {
    fn from(group: ResourceGroup) -> Self {
        Self {
            id: group.id,
            type_code: group.type_code,
            name: group.name,
            external_id: group.external_id,
            parent_id: group.parent_id,
            created_at: group.created_at.to_rfc3339(),
            updated_at: group.updated_at.to_rfc3339(),
        }
    }
}

/// Request DTO for moving a resource group
#[derive(Debug, Deserialize, Serialize)]
pub struct MoveGroupRequest {
    #[serde(default)]
    pub new_parent_id: Option<String>,
}

/// Response DTO for hierarchy query results (includes depth)
#[derive(Debug, Serialize)]
pub struct HierarchyGroupResponse {
    pub id: String,
    pub type_code: String,
    pub name: String,
    pub external_id: Option<String>,
    pub parent_id: Option<String>,
    pub created_at: String,
    pub updated_at: String,
    pub depth: i64,
}

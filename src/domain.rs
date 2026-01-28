// Domain models for resource-group system

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

/// Resource Group Type domain entity
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ResourceGroupType {
    pub code: String,
    pub allowed_parent_types: Vec<String>,
    pub owner_id: String,
    pub owner_type: String,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

impl ResourceGroupType {
    /// Create a new ResourceGroupType
    pub fn new(
        code: String,
        allowed_parent_types: Vec<String>,
        owner_id: String,
        owner_type: String,
    ) -> Self {
        let now = Utc::now();
        Self {
            code,
            allowed_parent_types,
            owner_id,
            owner_type,
            created_at: now,
            updated_at: now,
        }
    }
}

/// Resource Group domain entity
// @fdd-state:fdd-resource-group-feature-group-management-state-group:ph-1
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ResourceGroup {
    pub id: String,
    pub type_code: String,
    pub name: String,
    pub external_id: Option<String>,
    pub parent_id: Option<String>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

impl ResourceGroup {
    /// Create a new ResourceGroup
    pub fn new(
        id: String,
        type_code: String,
        name: String,
        external_id: Option<String>,
        parent_id: Option<String>,
    ) -> Self {
        let now = Utc::now();
        Self {
            id,
            type_code,
            name,
            external_id,
            parent_id,
            created_at: now,
            updated_at: now,
        }
    }
}

/// Resource Group Reference domain entity
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ResourceGroupReference {
    pub id: String,
    pub group_id: String,
    pub external_resource_id: String,
    pub external_resource_type: String,
    pub created_at: DateTime<Utc>,
}

impl ResourceGroupReference {
    /// Create a new ResourceGroupReference
    pub fn new(
        id: String,
        group_id: String,
        external_resource_id: String,
        external_resource_type: String,
    ) -> Self {
        Self {
            id,
            group_id,
            external_resource_id,
            external_resource_type,
            created_at: Utc::now(),
        }
    }
}

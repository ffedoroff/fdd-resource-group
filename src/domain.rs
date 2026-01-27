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

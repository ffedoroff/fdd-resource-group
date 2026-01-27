-- Migration: Create resource_group_references table
-- Table for storing external resource references linked to resource groups

CREATE TABLE IF NOT EXISTS resource_group_references (
    id TEXT PRIMARY KEY,
    group_id TEXT NOT NULL,
    external_resource_id TEXT NOT NULL,
    external_resource_type TEXT NOT NULL,
    created_at TIMESTAMP NOT NULL DEFAULT CURRENT_TIMESTAMP,
    FOREIGN KEY (group_id) REFERENCES resource_groups(id)
);

CREATE INDEX IF NOT EXISTS idx_resource_group_references_group_id ON resource_group_references(group_id);
CREATE INDEX IF NOT EXISTS idx_resource_group_references_external_resource ON resource_group_references(external_resource_id, external_resource_type);

-- Unique constraint to prevent duplicate references
CREATE UNIQUE INDEX IF NOT EXISTS idx_resource_group_references_unique ON resource_group_references(group_id, external_resource_id, external_resource_type);

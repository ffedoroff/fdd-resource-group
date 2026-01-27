-- Migration: Create resource_groups table
-- Table for storing resource group entities

CREATE TABLE IF NOT EXISTS resource_groups (
    id TEXT PRIMARY KEY,
    type_code TEXT NOT NULL,
    name TEXT NOT NULL,
    external_id TEXT,
    parent_id TEXT,
    created_at TIMESTAMP NOT NULL DEFAULT CURRENT_TIMESTAMP,
    updated_at TIMESTAMP NOT NULL DEFAULT CURRENT_TIMESTAMP,
    FOREIGN KEY (type_code) REFERENCES resource_group_types(code),
    FOREIGN KEY (parent_id) REFERENCES resource_groups(id)
);

CREATE INDEX IF NOT EXISTS idx_resource_groups_type_code ON resource_groups(type_code);
CREATE INDEX IF NOT EXISTS idx_resource_groups_parent_id ON resource_groups(parent_id);
CREATE INDEX IF NOT EXISTS idx_resource_groups_external_id ON resource_groups(external_id);
CREATE INDEX IF NOT EXISTS idx_resource_groups_updated_at ON resource_groups(updated_at);

-- Create a trigger to update updated_at on UPDATE
CREATE TRIGGER IF NOT EXISTS update_resource_groups_updated_at
    AFTER UPDATE ON resource_groups
    FOR EACH ROW
BEGIN
    UPDATE resource_groups
    SET updated_at = CURRENT_TIMESTAMP
    WHERE id = NEW.id;
END;

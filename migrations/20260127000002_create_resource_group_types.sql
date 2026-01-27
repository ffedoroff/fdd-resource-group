-- Migration: Create resource_group_types table
-- Table for storing resource group type definitions

CREATE TABLE IF NOT EXISTS resource_group_types (
    code TEXT PRIMARY KEY,
    allowed_parent_types TEXT, -- JSON array of type codes
    owner_id TEXT NOT NULL,
    owner_type TEXT NOT NULL DEFAULT 'application',
    created_at TIMESTAMP NOT NULL DEFAULT CURRENT_TIMESTAMP,
    updated_at TIMESTAMP NOT NULL DEFAULT CURRENT_TIMESTAMP,
    CHECK (LENGTH(code) >= 1 AND LENGTH(code) <= 63),
    CHECK (code NOT LIKE '% %'), -- No spaces
    CHECK (owner_type IN ('application', 'user'))
);

CREATE INDEX IF NOT EXISTS idx_resource_group_types_owner ON resource_group_types(owner_id, owner_type);
CREATE INDEX IF NOT EXISTS idx_resource_group_types_updated_at ON resource_group_types(updated_at);

-- Create a trigger to update updated_at on UPDATE
CREATE TRIGGER IF NOT EXISTS update_resource_group_types_updated_at
    AFTER UPDATE ON resource_group_types
    FOR EACH ROW
BEGIN
    UPDATE resource_group_types
    SET updated_at = CURRENT_TIMESTAMP
    WHERE code = NEW.code;
END;

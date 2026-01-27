-- Migration: Create closure_table
-- Closure Table pattern for efficient hierarchy queries

CREATE TABLE IF NOT EXISTS closure_table (
    ancestor_id TEXT NOT NULL,
    descendant_id TEXT NOT NULL,
    depth INTEGER NOT NULL,
    PRIMARY KEY (ancestor_id, descendant_id),
    FOREIGN KEY (ancestor_id) REFERENCES resource_groups(id),
    FOREIGN KEY (descendant_id) REFERENCES resource_groups(id),
    CHECK (depth >= 0)
);

CREATE INDEX IF NOT EXISTS idx_closure_table_ancestor ON closure_table(ancestor_id);
CREATE INDEX IF NOT EXISTS idx_closure_table_descendant ON closure_table(descendant_id);
CREATE INDEX IF NOT EXISTS idx_closure_table_depth ON closure_table(depth);

# Domain Model

**Version**: 1.0  
**Last Updated**: 2026-01-27  
**Purpose**: Define domain model structure and entity formats for resource-group

---

## Overview

Resource-group uses **JSON Schema** for domain model definitions and **SQLite tables** for persistence.

**Key principle**: Domain entities are defined in JSON Schema, validated at application boundary, and persisted in SQLite with Closure Table pattern for hierarchy queries.

---

## Core Entities

### ResourceGroupType

**ID**: `fdd-resource-group-db-table-resource-group-types`

**Schema** (JSON Schema):
- `code`: string (1-63 chars, no spaces, case-insensitive unique)
- `allowed_parent_types`: array of strings (type codes)
- `owner_id`: string (required)
- `owner_type`: string (required, e.g., "application")
- `created_at`: timestamp
- `updated_at`: timestamp

**Database Table**: `resource_group_types`
- Primary Key: `code`
- Constraints: UNIQUE (case-insensitive), length 1-63, no spaces

### ResourceGroup

**ID**: `fdd-resource-group-db-table-resource-groups`

**Schema** (JSON Schema):
- `id`: string (UUID, primary key)
- `type_code`: string (foreign key to resource_group_types.code)
- `name`: string (required)
- `external_id`: string (optional)
- `parent_id`: string (optional, foreign key to resource_groups.id, NULL for root)
- `created_at`: timestamp
- `updated_at`: timestamp

**Database Table**: `resource_groups`
- Primary Key: `id`
- Foreign Keys: `type_code` → `resource_group_types.code`, `parent_id` → `resource_groups.id`

### ResourceGroupReference

**ID**: `fdd-resource-group-db-table-resource-group-references`

**Schema** (JSON Schema):
- `id`: string (UUID, primary key)
- `group_id`: string (foreign key to resource_groups.id)
- `external_resource_id`: string (required)
- `external_resource_type`: string (required)
- `created_at`: timestamp

**Database Table**: `resource_group_references`
- Primary Key: `id`
- Foreign Key: `group_id` → `resource_groups.id`

### ClosureTable

**ID**: `fdd-resource-group-db-table-closure-table`

**Schema** (for hierarchy queries):
- `ancestor_id`: string (foreign key to resource_groups.id)
- `descendant_id`: string (foreign key to resource_groups.id)
- `depth`: integer (distance from ancestor to descendant)

**Database Table**: `closure_table`
- Primary Key: (`ancestor_id`, `descendant_id`)
- Foreign Keys: `ancestor_id` → `resource_groups.id`, `descendant_id` → `resource_groups.id`

---

## Relationships

**Type Hierarchy**:
- `ResourceGroupType` → `ResourceGroupType`: `allowed_parent_types` defines valid parent-child relationships

**Group Hierarchy**:
- `ResourceGroup` → `ResourceGroup`: `parent_id` forms the hierarchy
- `ClosureTable` stores all ancestor-descendant paths for efficient queries

**References**:
- `ResourceGroup` → `ResourceGroupReference`: groups may have multiple external resource references

---

## Core Invariants

1. **Type Code Format**: 1-63 characters, no spaces, case-insensitive unique
2. **Type Compatibility**: Parent-child relationships must comply with type definitions (`allowed_parent_types`)
3. **No Cycles**: Hierarchy must not contain circular references
4. **Deletion Protection**: Groups with active references cannot be deleted
5. **Depth Constraint**: Hierarchy depth must not exceed `max_depth` (configurable, max 10)
6. **Width Constraint**: Hierarchy width must not exceed `max_width` (if configured)

---

## Domain Model Location

**JSON Schema**: `schemas/` (to be created)

**Database Schema**: SQLite migrations (SQLx)

---

## Source

**Discovered from**:
- `architecture/DESIGN.md` - Section C.1 (Domain Model), Section C.5 (Database schemas & tables)
- `architecture/PRD.md` - Entity requirements

---

## Validation Checklist

Agent MUST verify before implementation:
- [ ] JSON Schema files exist in `schemas/` directory
- [ ] SQLite tables match schema definitions
- [ ] Foreign key constraints are enforced
- [ ] Type code validation is implemented
- [ ] Closure Table is maintained on hierarchy changes
- [ ] Invariants are enforced at application layer

**Self-test**:
- [ ] Did I check all criteria?
- [ ] Are entity definitions complete?
- [ ] Do relationships match DESIGN.md?

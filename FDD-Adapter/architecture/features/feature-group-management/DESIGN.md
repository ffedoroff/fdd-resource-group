# Feature Design: Group Management

## A. Feature Context

**Feature ID**: `fdd-resource-group-feature-group-management`

**Status**: ✅ IMPLEMENTED

### 1. Overview

This feature provides CRUD operations for resource groups with type validation, hierarchy integrity checks, and cycle prevention. Resource groups are organized into hierarchical structures where parent-child relationships must comply with type definitions. The feature maintains Closure Table for efficient hierarchy queries and enforces depth/width constraints.

### 2. Purpose

The Group Management feature enables applications to create and manage resource groups in hierarchical structures with strict type validation and integrity guarantees. Without this feature, the system cannot manage resource groups or enforce hierarchy constraints. This feature is foundational for hierarchy queries and reference management.

### 3. Actors

- `fdd-resource-group-actor-application-service` - External applications that create and manage resource groups through the REST API

### 4. References

- Overall Design: [DESIGN.md](../../DESIGN.md)
- Dependencies: [feature-rest-api-foundation](../feature-rest-api-foundation/) `ph-2` (authentication middleware), [feature-type-management](../feature-type-management/) `ph-1` (type CRUD endpoints)

## B. Actor Flows (FDL)

### Application Service Creates Resource Group

- [x] **ID**: `fdd-resource-group-feature-group-management-flow-create-group`

<!-- fdd-id-content -->
**Actor**: `fdd-resource-group-actor-application-service`

**Success Scenarios**:
- Application provides valid group data with valid parent-child type relationship, receives 201 Created with group data
- Application creates root group (no parent), receives 201 Created

**Error Scenarios**:
- Invalid type code results in 400 Bad Request
- Invalid parent-child type relationship results in 400 Bad Request
- Hierarchy depth constraint violation results in 400 Bad Request
- Hierarchy width constraint violation results in 400 Bad Request
- Parent group not found results in 404 Not Found

**Steps**:
1. [x] - `ph-1` - Application Service constructs HTTP request: POST /groups with JSON body (type_code, name, external_id, parent_id) - `inst-construct-create-request`
2. [x] - `ph-1` - API: HTTP request arrives at Axum HTTP server with Bearer token - `inst-receive-request`
3. [x] - `ph-2` - Authentication middleware validates Bearer token and extracts application_id - `inst-authenticate`
4. [x] - `ph-1` - Route handler receives request and extracts JSON body - `inst-extract-body`
5. [x] - `ph-2` - DB: SELECT * FROM resource_group_types WHERE code = ? - `inst-db-validate-type-exists`
6. [x] - `ph-2` - **IF** type not found - `inst-check-type-exists`
   1. [x] - `ph-3` - API: RETURN 400 Bad Request with RFC-9457 Problem Details (type: "https://example.com/probs/validation-error", detail: "Type not found: {type_code}") - `inst-return-type-not-found`
7. [x] - `ph-2` - **ELSE** - `inst-type-exists`
   1. [x] - `ph-2` - **IF** parent_id is provided - `inst-check-parent-provided`
      1. [x] - `ph-1` - DB: SELECT * FROM resource_groups WHERE id = ? - `inst-db-select-parent`
      2. [x] - `ph-1` - **IF** parent not found - `inst-check-parent-exists`
         1. [x] - `ph-3` - API: RETURN 404 Not Found with RFC-9457 Problem Details (detail: "Parent group not found: {parent_id}") - `inst-return-parent-not-found`
      3. [x] - `ph-1` - **ELSE** - `inst-parent-exists`
         1. [x] - `ph-2` - DB: SELECT allowed_parent_types FROM resource_group_types WHERE code = ? - `inst-db-get-allowed-parents`
         2. [x] - `ph-2` - **IF** parent.type_code not in allowed_parent_types - `inst-check-type-compatibility`
            1. [x] - `ph-3` - API: RETURN 400 Bad Request with RFC-9457 Problem Details (detail: "Type {type_code} cannot have parent of type {parent.type_code}") - `inst-return-type-incompatible`
         3. [x] - `ph-2` - **ELSE** - `inst-types-compatible`
            1. [x] - `ph-3` - Check hierarchy depth constraint using `fdd-resource-group-feature-group-management-algo-check-depth` - `inst-check-depth`
            2. [x] - `ph-3` - **IF** depth constraint violated - `inst-check-depth-result`
               1. [x] - `ph-3` - API: RETURN 400 Bad Request with RFC-9457 Problem Details (detail: "Hierarchy depth constraint violated: max_depth={max_depth}") - `inst-return-depth-error`
            3. [x] - `ph-3` - **ELSE** - `inst-depth-ok`
               1. [x] - `ph-3` - Check hierarchy width constraint using `fdd-resource-group-feature-group-management-algo-check-width` - `inst-check-width`
               2. [x] - `ph-3` - **IF** width constraint violated - `inst-check-width-result`
                  1. [x] - `ph-3` - API: RETURN 400 Bad Request with RFC-9457 Problem Details (detail: "Hierarchy width constraint violated: max_width={max_width}") - `inst-return-width-error`
               3. [x] - `ph-3` - **ELSE** - `inst-width-ok`
                  1. [x] - `ph-1` - Generate UUID for new group - `inst-generate-id`
                  2. [x] - `ph-1` - DB: BEGIN TRANSACTION - `inst-begin-transaction`
                  3. [x] - `ph-1` - DB: INSERT INTO resource_groups (id, type_code, name, external_id, parent_id, created_at, updated_at) VALUES (?, ?, ?, ?, ?, NOW(), NOW()) - `inst-db-insert-group`
                  4. [x] - `ph-4` - Update Closure Table using `fdd-resource-group-feature-group-management-algo-update-closure-table` - `inst-update-closure`
                  5. [x] - `ph-1` - DB: COMMIT TRANSACTION - `inst-commit-transaction`
                  6. [x] - `ph-1` - DB: SELECT * FROM resource_groups WHERE id = ? - `inst-db-select-created`
                  7. [x] - `ph-1` - API: RETURN 201 Created with Location header /groups/{id} and JSON body with group data - `inst-return-created`
   2. [x] - `ph-2` - **ELSE** (root group, no parent) - `inst-root-group`
      1. [x] - `ph-1` - Generate UUID for new group - `inst-generate-id-root`
      2. [x] - `ph-1` - DB: BEGIN TRANSACTION - `inst-begin-transaction-root`
      3. [x] - `ph-1` - DB: INSERT INTO resource_groups (id, type_code, name, external_id, parent_id, created_at, updated_at) VALUES (?, ?, ?, ?, NULL, NOW(), NOW()) - `inst-db-insert-root`
      4. [x] - `ph-4` - Update Closure Table using `fdd-resource-group-feature-group-management-algo-update-closure-table` - `inst-update-closure-root`
      5. [x] - `ph-1` - DB: COMMIT TRANSACTION - `inst-commit-transaction-root`
      6. [x] - `ph-1` - DB: SELECT * FROM resource_groups WHERE id = ? - `inst-db-select-created-root`
      7. [x] - `ph-1` - API: RETURN 201 Created with Location header /groups/{id} and JSON body with group data - `inst-return-created-root`
<!-- fdd-id-content -->

### Application Service Retrieves Resource Group

- [x] **ID**: `fdd-resource-group-feature-group-management-flow-get-group`

<!-- fdd-id-content -->
**Actor**: `fdd-resource-group-actor-application-service`

**Success Scenarios**:
- Application provides valid group ID, receives 200 OK with group data
- Application receives 404 Not Found for non-existent group

**Error Scenarios**:
- Group ID not found results in 404 Not Found

**Steps**:
1. [x] - `ph-1` - Application Service constructs HTTP request: GET /groups/{id} - `inst-construct-get-request`
2. [x] - `ph-1` - API: HTTP request arrives at Axum HTTP server with Bearer token - `inst-receive-request`
3. [x] - `ph-2` - Authentication middleware validates Bearer token - `inst-authenticate`
4. [x] - `ph-1` - Route handler extracts group ID from path parameter - `inst-extract-id`
5. [x] - `ph-1` - DB: SELECT * FROM resource_groups WHERE id = ? - `inst-db-select-group`
6. [x] - `ph-1` - **IF** group not found - `inst-check-found`
   1. [x] - `ph-3` - API: RETURN 404 Not Found with RFC-9457 Problem Details (type: "https://example.com/probs/not-found", detail: "Group not found: {id}") - `inst-return-not-found`
7. [x] - `ph-1` - **ELSE** - `inst-group-found`
   1. [x] - `ph-1` - API: RETURN 200 OK with JSON body containing group data (id, type_code, name, external_id, parent_id, created_at, updated_at) - `inst-return-group`
<!-- fdd-id-content -->

### Application Service Updates Resource Group

- [x] **ID**: `fdd-resource-group-feature-group-management-flow-update-group`

<!-- fdd-id-content -->
**Actor**: `fdd-resource-group-actor-application-service`

**Success Scenarios**:
- Application provides valid update data, receives 200 OK with updated group data
- Application updates name or external_id without changing parent

**Error Scenarios**:
- Group not found results in 404 Not Found
- Attempting to change parent results in 400 Bad Request (parent changes require move operation)

**Steps**:
1. [x] - `ph-1` - Application Service constructs HTTP request: PATCH /groups/{id} with JSON body (name, external_id) - `inst-construct-update-request`
2. [x] - `ph-1` - API: HTTP request arrives at Axum HTTP server with Bearer token - `inst-receive-request`
3. [x] - `ph-2` - Authentication middleware validates Bearer token - `inst-authenticate`
4. [x] - `ph-1` - Route handler extracts group ID from path parameter and JSON body - `inst-extract-params`
5. [x] - `ph-1` - DB: SELECT * FROM resource_groups WHERE id = ? - `inst-db-select-group`
6. [x] - `ph-1` - **IF** group not found - `inst-check-found`
   1. [x] - `ph-3` - API: RETURN 404 Not Found with RFC-9457 Problem Details - `inst-return-not-found`
7. [x] - `ph-1` - **ELSE** - `inst-group-found`
   1. [x] - `ph-1` - **IF** request body contains parent_id - `inst-check-parent-in-body`
      1. [x] - `ph-3` - API: RETURN 400 Bad Request with RFC-9457 Problem Details (detail: "Parent changes require POST /groups/{id}/move endpoint") - `inst-return-parent-change-error`
   2. [x] - `ph-1` - **ELSE** - `inst-no-parent-change`
      1. [x] - `ph-1` - DB: UPDATE resource_groups SET name = COALESCE(?, name), external_id = COALESCE(?, external_id), updated_at = NOW() WHERE id = ? - `inst-db-update-group`
      2. [x] - `ph-1` - DB: SELECT * FROM resource_groups WHERE id = ? - `inst-db-select-updated`
      3. [x] - `ph-1` - API: RETURN 200 OK with JSON body containing updated group data - `inst-return-updated`
<!-- fdd-id-content -->

### Application Service Moves Subtree

- [x] **ID**: `fdd-resource-group-feature-group-management-flow-move-subtree`

<!-- fdd-id-content -->
**Actor**: `fdd-resource-group-actor-application-service`

**Success Scenarios**:
- Application moves subtree to valid new parent with compatible types, receives 200 OK
- Application moves subtree to root (parent_id = null), receives 200 OK

**Error Scenarios**:
- Cycle detected (new parent is descendant) results in 400 Bad Request
- Type incompatibility results in 400 Bad Request
- Hierarchy depth constraint violation results in 400 Bad Request
- Hierarchy width constraint violation results in 400 Bad Request
- Group or new parent not found results in 404 Not Found

**Steps**:
1. [x] - `ph-1` - Application Service constructs HTTP request: POST /groups/{id}/move with JSON body (new_parent_id) - `inst-construct-move-request`
2. [x] - `ph-1` - API: HTTP request arrives at Axum HTTP server with Bearer token - `inst-receive-request`
3. [x] - `ph-2` - Authentication middleware validates Bearer token - `inst-authenticate`
4. [x] - `ph-1` - Route handler extracts group ID from path parameter and new_parent_id from JSON body - `inst-extract-params`
5. [x] - `ph-1` - DB: SELECT * FROM resource_groups WHERE id = ? - `inst-db-select-group`
6. [x] - `ph-1` - **IF** group not found - `inst-check-group-found`
   1. [x] - `ph-3` - API: RETURN 404 Not Found with RFC-9457 Problem Details - `inst-return-group-not-found`
7. [x] - `ph-1` - **ELSE** - `inst-group-found`
   1. [x] - `ph-1` - **IF** new_parent_id is provided - `inst-check-new-parent-provided`
      1. [x] - `ph-1` - DB: SELECT * FROM resource_groups WHERE id = ? - `inst-db-select-new-parent`
      2. [x] - `ph-1` - **IF** new parent not found - `inst-check-new-parent-found`
         1. [x] - `ph-3` - API: RETURN 404 Not Found with RFC-9457 Problem Details (detail: "New parent group not found") - `inst-return-new-parent-not-found`
      3. [x] - `ph-1` - **ELSE** - `inst-new-parent-found`
         1. [x] - `ph-3` - Check for cycle using `fdd-resource-group-feature-group-management-algo-detect-cycle` - `inst-check-cycle`
         2. [x] - `ph-3` - **IF** cycle detected (new_parent is descendant of group) - `inst-check-cycle-result`
            1. [x] - `ph-3` - API: RETURN 400 Bad Request with RFC-9457 Problem Details (type: "https://example.com/probs/cycle-detected", detail: "Cannot move group: new parent is a descendant, would create cycle") - `inst-return-cycle-error`
         3. [x] - `ph-3` - **ELSE** - `inst-no-cycle`
            1. [x] - `ph-2` - DB: SELECT allowed_parent_types FROM resource_group_types WHERE code = ? - `inst-db-get-allowed-parents`
            2. [x] - `ph-2` - **IF** new_parent.type_code not in allowed_parent_types - `inst-check-type-compatibility`
               1. [x] - `ph-3` - API: RETURN 400 Bad Request with RFC-9457 Problem Details (detail: "Type {group.type_code} cannot have parent of type {new_parent.type_code}") - `inst-return-type-incompatible`
            3. [x] - `ph-2` - **ELSE** - `inst-types-compatible`
               1. [x] - `ph-3` - Check hierarchy depth constraint using `fdd-resource-group-feature-group-management-algo-check-depth` - `inst-check-depth`
               2. [x] - `ph-3` - **IF** depth constraint violated - `inst-check-depth-result`
                  1. [x] - `ph-3` - API: RETURN 400 Bad Request with RFC-9457 Problem Details (detail: "Hierarchy depth constraint violated") - `inst-return-depth-error`
               3. [x] - `ph-3` - **ELSE** - `inst-depth-ok`
                  1. [x] - `ph-3` - Check hierarchy width constraint using `fdd-resource-group-feature-group-management-algo-check-width` - `inst-check-width`
                  2. [x] - `ph-3` - **IF** width constraint violated - `inst-check-width-result`
                     1. [x] - `ph-3` - API: RETURN 400 Bad Request with RFC-9457 Problem Details (detail: "Hierarchy width constraint violated") - `inst-return-width-error`
                  3. [x] - `ph-3` - **ELSE** - `inst-width-ok`
                     1. [x] - `ph-1` - DB: BEGIN TRANSACTION - `inst-begin-transaction`
                     2. [x] - `ph-1` - DB: UPDATE resource_groups SET parent_id = ?, updated_at = NOW() WHERE id = ? - `inst-db-update-parent`
                     3. [x] - `ph-4` - Rebuild Closure Table subtree using `fdd-resource-group-feature-group-management-algo-rebuild-closure-subtree` - `inst-rebuild-closure`
                     4. [x] - `ph-1` - DB: COMMIT TRANSACTION - `inst-commit-transaction`
                     5. [x] - `ph-1` - API: RETURN 200 OK - `inst-return-success`
   2. [x] - `ph-1` - **ELSE** (move to root, new_parent_id is null) - `inst-move-to-root`
      1. [x] - `ph-1` - DB: BEGIN TRANSACTION - `inst-begin-transaction-root`
      2. [x] - `ph-1` - DB: UPDATE resource_groups SET parent_id = NULL, updated_at = NOW() WHERE id = ? - `inst-db-update-parent-root`
      3. [x] - `ph-4` - Rebuild Closure Table subtree using `fdd-resource-group-feature-group-management-algo-rebuild-closure-subtree` - `inst-rebuild-closure-root`
      4. [x] - `ph-1` - DB: COMMIT TRANSACTION - `inst-commit-transaction-root`
      5. [x] - `ph-1` - API: RETURN 200 OK - `inst-return-success-root`
<!-- fdd-id-content -->

### Application Service Deletes Resource Group

- [x] **ID**: `fdd-resource-group-feature-group-management-flow-delete-group`

<!-- fdd-id-content -->
**Actor**: `fdd-resource-group-actor-application-service`

**Success Scenarios**:
- Application deletes group with no children and no references, receives 204 No Content
- Application receives 409 Conflict if group has children or references

**Error Scenarios**:
- Group has children results in 409 Conflict
- Group has references results in 409 Conflict (handled by reference-management feature)
- Group not found results in 404 Not Found

**Steps**:
1. [x] - `ph-1` - Application Service constructs HTTP request: DELETE /groups/{id} - `inst-construct-delete-request`
2. [x] - `ph-1` - API: HTTP request arrives at Axum HTTP server with Bearer token - `inst-receive-request`
3. [x] - `ph-2` - Authentication middleware validates Bearer token - `inst-authenticate`
4. [x] - `ph-1` - Route handler extracts group ID from path parameter - `inst-extract-id`
5. [x] - `ph-1` - DB: SELECT * FROM resource_groups WHERE id = ? - `inst-db-select-group`
6. [x] - `ph-1` - **IF** group not found - `inst-check-found`
   1. [x] - `ph-3` - API: RETURN 404 Not Found with RFC-9457 Problem Details - `inst-return-not-found`
7. [x] - `ph-1` - **ELSE** - `inst-group-found`
   1. [x] - `ph-1` - DB: SELECT COUNT(*) FROM resource_groups WHERE parent_id = ? - `inst-db-check-children`
   2. [x] - `ph-1` - **IF** count > 0 - `inst-check-children-exist`
      1. [x] - `ph-3` - API: RETURN 409 Conflict with RFC-9457 Problem Details (type: "https://example.com/probs/group-has-children", detail: "Cannot delete group: has child groups") - `inst-return-children-error`
   3. [x] - `ph-1` - **ELSE** - `inst-no-children`
      1. [x] - `ph-1` - DB: SELECT COUNT(*) FROM resource_group_references WHERE group_id = ? - `inst-db-check-references`
      2. [x] - `ph-1` - **IF** count > 0 - `inst-check-references-exist`
         1. [x] - `ph-3` - API: RETURN 409 Conflict with RFC-9457 Problem Details (type: "https://example.com/probs/group-has-references", detail: "Cannot delete group: has active references") - `inst-return-references-error`
      3. [x] - `ph-1` - **ELSE** - `inst-no-references`
         1. [x] - `ph-1` - DB: BEGIN TRANSACTION - `inst-begin-transaction`
         2. [x] - `ph-4` - Delete Closure Table entries: DELETE FROM closure_table WHERE ancestor_id = ? OR descendant_id = ? - `inst-db-delete-closure`
         3. [x] - `ph-1` - DB: DELETE FROM resource_groups WHERE id = ? - `inst-db-delete-group`
         4. [x] - `ph-1` - DB: COMMIT TRANSACTION - `inst-commit-transaction`
         5. [x] - `ph-1` - API: RETURN 204 No Content - `inst-return-deleted`
<!-- fdd-id-content -->

## C. Algorithms (FDL)

### Validate Type Compatibility

- [x] **ID**: `fdd-resource-group-feature-group-management-algo-validate-type-compatibility`

<!-- fdd-id-content -->
**Input**: Child type code, parent type code

**Output**: Boolean (true if compatible, false otherwise)

**Steps**:
1. [x] - `ph-2` - DB: SELECT allowed_parent_types FROM resource_group_types WHERE code = ? - `inst-db-get-allowed-parents`
2. [x] - `ph-2` - **IF** type not found - `inst-check-type-found`
   1. [x] - `ph-2` - **RETURN** false - `inst-return-type-not-found`
3. [x] - `ph-2` - Parse allowed_parent_types JSON array - `inst-parse-allowed-parents`
4. [x] - `ph-2` - **IF** parent_type_code in allowed_parent_types - `inst-check-parent-in-list`
   1. [x] - `ph-2` - **RETURN** true - `inst-return-compatible`
5. [x] - `ph-2` - **ELSE** - `inst-not-compatible`
   1. [x] - `ph-2` - **RETURN** false - `inst-return-incompatible`
<!-- fdd-id-content -->

### Detect Cycle

- [x] **ID**: `fdd-resource-group-feature-group-management-algo-detect-cycle`

<!-- fdd-id-content -->
**Input**: Group ID to move, new parent ID

**Output**: Boolean (true if cycle detected, false otherwise)

**Steps**:
1. [x] - `ph-3` - DB: SELECT descendant_id FROM closure_table WHERE ancestor_id = ? AND depth > 0 - `inst-db-get-descendants`
2. [x] - `ph-3` - **IF** new_parent_id in descendants list - `inst-check-parent-in-descendants`
   1. [x] - `ph-3` - **RETURN** true (cycle detected) - `inst-return-cycle-detected`
3. [x] - `ph-3` - **ELSE** - `inst-no-cycle`
   1. [x] - `ph-3` - **RETURN** false (no cycle) - `inst-return-no-cycle`
<!-- fdd-id-content -->

### Check Hierarchy Depth

- [x] **ID**: `fdd-resource-group-feature-group-management-algo-check-depth`

<!-- fdd-id-content -->
**Input**: Parent group ID (or null for root), max_depth configuration

**Output**: Boolean (true if depth OK, false if constraint violated)

**Steps**:
1. [x] - `ph-3` - **IF** parent_id is NULL (root group) - `inst-check-root`
   1. [x] - `ph-3` - **RETURN** true (depth = 0, always OK) - `inst-return-root-ok`
2. [x] - `ph-3` - **ELSE** - `inst-not-root`
   1. [x] - `ph-3` - DB: SELECT MAX(depth) FROM closure_table WHERE descendant_id = ? - `inst-db-get-max-depth`
   2. [x] - `ph-3` - Calculate new depth = max_depth + 1 - `inst-calculate-new-depth`
   3. [x] - `ph-3` - **IF** new_depth > max_depth - `inst-check-depth-violation`
      1. [x] - `ph-3` - **RETURN** false (constraint violated) - `inst-return-depth-violated`
   4. [x] - `ph-3` - **ELSE** - `inst-depth-ok`
      1. [x] - `ph-3` - **RETURN** true (depth OK) - `inst-return-depth-ok`
<!-- fdd-id-content -->

### Check Hierarchy Width

- [x] **ID**: `fdd-resource-group-feature-group-management-algo-check-width`

<!-- fdd-id-content -->
**Input**: Parent group ID (or null for root), max_width configuration (optional)

**Output**: Boolean (true if width OK, false if constraint violated)

**Steps**:
1. [x] - `ph-3` - **IF** max_width is not configured - `inst-check-width-configured`
   1. [x] - `ph-3` - **RETURN** true (no width constraint) - `inst-return-no-constraint`
2. [x] - `ph-3` - **ELSE** - `inst-width-configured`
   1. [x] - `ph-3` - **IF** parent_id is NULL (root group) - `inst-check-root`
      1. [x] - `ph-3` - DB: SELECT COUNT(*) FROM resource_groups WHERE parent_id IS NULL - `inst-db-count-root-groups`
   2. [x] - `ph-3` - **ELSE** - `inst-not-root`
      1. [x] - `ph-3` - DB: SELECT COUNT(*) FROM resource_groups WHERE parent_id = ? - `inst-db-count-children`
   3. [x] - `ph-3` - Calculate new width = current_count + 1 - `inst-calculate-new-width`
   4. [x] - `ph-3` - **IF** new_width > max_width - `inst-check-width-violation`
      1. [x] - `ph-3` - **RETURN** false (constraint violated) - `inst-return-width-violated`
   5. [x] - `ph-3` - **ELSE** - `inst-width-ok`
      1. [x] - `ph-3` - **RETURN** true (width OK) - `inst-return-width-ok`
<!-- fdd-id-content -->

### Update Closure Table for New Group

- [x] **ID**: `fdd-resource-group-feature-group-management-algo-update-closure-table`

<!-- fdd-id-content -->
**Input**: New group ID, parent ID (or null for root)

**Output**: None (updates closure_table)

**Steps**:
1. [x] - `ph-4` - Insert self-reference: DB: INSERT INTO closure_table (ancestor_id, descendant_id, depth) VALUES (?, ?, 0) - `inst-insert-self-ref`
2. [x] - `ph-4` - **IF** parent_id is not NULL - `inst-check-parent-provided`
   1. [x] - `ph-4` - DB: SELECT ancestor_id, depth FROM closure_table WHERE descendant_id = ? - `inst-db-get-parent-ancestors`
   2. [x] - `ph-4` - **FOR EACH** (ancestor_id, depth) in parent ancestors - `inst-for-each-ancestor`
      1. [x] - `ph-4` - DB: INSERT INTO closure_table (ancestor_id, descendant_id, depth) VALUES (?, ?, depth + 1) - `inst-insert-ancestor-path`
   3. [x] - `ph-4` - DB: INSERT INTO closure_table (ancestor_id, descendant_id, depth) VALUES (?, ?, 1) - `inst-insert-direct-parent`
3. [x] - `ph-4` - **ELSE** (root group) - `inst-root-group`
   1. [x] - `ph-4` - Only self-reference inserted (already done in step 1) - `inst-self-ref-only`
<!-- fdd-id-content -->

### Rebuild Closure Table Subtree

- [x] **ID**: `fdd-resource-group-feature-group-management-algo-rebuild-closure-subtree`

<!-- fdd-id-content -->
**Input**: Group ID that was moved

**Output**: None (rebuilds closure_table entries for subtree)

**Steps**:
1. [x] - `ph-4` - DB: DELETE FROM closure_table WHERE descendant_id IN (SELECT descendant_id FROM closure_table WHERE ancestor_id = ?) - `inst-delete-old-paths`
2. [x] - `ph-4` - DB: SELECT id FROM resource_groups WHERE id = ? OR id IN (SELECT descendant_id FROM closure_table WHERE ancestor_id = ? AND depth > 0) - `inst-db-get-subtree-ids`
3. [x] - `ph-4` - **FOR EACH** group_id in subtree - `inst-for-each-subtree-group`
   1. [x] - `ph-4` - Insert self-reference: DB: INSERT INTO closure_table (ancestor_id, descendant_id, depth) VALUES (?, ?, 0) - `inst-insert-self-ref`
   2. [x] - `ph-4` - DB: SELECT parent_id FROM resource_groups WHERE id = ? - `inst-db-get-parent`
   3. [x] - `ph-4` - **IF** parent_id is not NULL - `inst-check-has-parent`
      1. [x] - `ph-4` - DB: SELECT ancestor_id, depth FROM closure_table WHERE descendant_id = ? - `inst-db-get-parent-ancestors`
      2. [x] - `ph-4` - **FOR EACH** (ancestor_id, depth) in parent ancestors - `inst-for-each-ancestor`
         1. [x] - `ph-4` - Calculate relative depth from group to subtree member - `inst-calculate-relative-depth`
         2. [x] - `ph-4` - DB: INSERT INTO closure_table (ancestor_id, descendant_id, depth) VALUES (?, ?, calculated_depth) - `inst-insert-ancestor-path`
      3. [x] - `ph-4` - DB: INSERT INTO closure_table (ancestor_id, descendant_id, depth) VALUES (?, ?, relative_depth) - `inst-insert-direct-parent`
<!-- fdd-id-content -->

## D. States (FDL)

### Resource Group State Machine

- [x] **ID**: `fdd-resource-group-feature-group-management-state-group`

<!-- fdd-id-content -->
**States**: NOT_EXISTS, EXISTS, HAS_CHILDREN, HAS_REFERENCES, DELETED

**Initial State**: NOT_EXISTS

**Transitions**:
1. [x] - `ph-1` - **FROM** NOT_EXISTS **TO** EXISTS **WHEN** group is created via POST /groups - `inst-transition-create`
2. [x] - `ph-1` - **FROM** EXISTS **TO** HAS_CHILDREN **WHEN** first child group is created - `inst-transition-first-child`
3. [x] - `ph-1` - **FROM** HAS_CHILDREN **TO** EXISTS **WHEN** last child group is deleted - `inst-transition-last-child-deleted`
4. [x] - `ph-1` - **FROM** EXISTS **TO** HAS_REFERENCES **WHEN** first reference is created (handled by reference-management feature) - `inst-transition-first-reference`
5. [x] - `ph-1` - **FROM** HAS_REFERENCES **TO** EXISTS **WHEN** last reference is deleted (handled by reference-management feature) - `inst-transition-last-reference-deleted`
6. [x] - `ph-1` - **FROM** EXISTS **TO** DELETED **WHEN** group is deleted via DELETE /groups (only if no children and no references) - `inst-transition-delete`
<!-- fdd-id-content -->

## E. Requirements

### Create Resource Group

- [x] **ID**: `fdd-resource-group-feature-group-management-req-create-group`

<!-- fdd-id-content -->
**Status**: ✅ IMPLEMENTED

**Description**: The system SHALL provide an endpoint to create resource groups. The endpoint SHALL validate that the type exists. The endpoint SHALL validate parent-child type compatibility if parent is provided. The endpoint SHALL enforce hierarchy depth and width constraints. The endpoint SHALL update Closure Table for efficient hierarchy queries. The endpoint SHALL return 201 Created with Location header on success, or 400/404 with RFC-9457 Problem Details on error.

**Implementation details**:
- API: POST /groups endpoint accepts JSON body with type_code (string, required), name (string, required), external_id (string, optional), parent_id (string, optional). Returns 201 Created with Location: /groups/{id} header and JSON body containing created group. Returns 400 Bad Request for validation errors. Returns 404 Not Found if type or parent not found. All errors use RFC-9457 Problem Details format
- DB: INSERT INTO resource_groups (id, type_code, name, external_id, parent_id, created_at, updated_at) VALUES (?, ?, ?, ?, ?, NOW(), NOW()). SELECT queries validate type exists and parent exists. SELECT queries check type compatibility. INSERT INTO closure_table maintains ancestor-descendant relationships. All operations in transaction
- Type validation queries resource_group_types table. Parent-child compatibility checked against allowed_parent_types JSON array. Depth constraint checked using MAX(depth) from closure_table. Width constraint checked using COUNT(*) from resource_groups WHERE parent_id = ?

**References**:
- [Application Service Creates Resource Group](#application-service-creates-resource-group)
- [Validate Type Compatibility](#validate-type-compatibility)
- [Check Hierarchy Depth](#check-hierarchy-depth)
- [Check Hierarchy Width](#check-hierarchy-width)
- [Update Closure Table for New Group](#update-closure-table-for-new-group)

**Implements**:
- `fdd-resource-group-feature-group-management-flow-create-group`
- `fdd-resource-group-feature-group-management-algo-validate-type-compatibility`
- `fdd-resource-group-feature-group-management-algo-check-depth`
- `fdd-resource-group-feature-group-management-algo-check-width`
- `fdd-resource-group-feature-group-management-algo-update-closure-table`

**Phases**:
- [x] `ph-1`: POST /groups endpoint implementation, database insert, Closure Table update
- [x] `ph-2`: Type existence validation, type compatibility validation
- [x] `ph-3`: Hierarchy depth and width constraint enforcement
- [x] `ph-4`: Closure Table maintenance for new groups
<!-- fdd-id-content -->

### Retrieve Resource Group

- [x] **ID**: `fdd-resource-group-feature-group-management-req-get-group`

<!-- fdd-id-content -->
**Status**: ✅ IMPLEMENTED

**Description**: The system SHALL provide an endpoint to retrieve a resource group by ID. The endpoint SHALL return 200 OK with group data on success, or 404 Not Found with RFC-9457 Problem Details if group does not exist.

**Implementation details**:
- API: GET /groups/{id} endpoint returns JSON body with group data (id, type_code, name, external_id, parent_id, created_at, updated_at). Returns 404 Not Found with RFC-9457 Problem Details if group not found
- DB: SELECT * FROM resource_groups WHERE id = ? query retrieves group by ID

**References**:
- [Application Service Retrieves Resource Group](#application-service-retrieves-resource-group)

**Implements**:
- `fdd-resource-group-feature-group-management-flow-get-group`

**Phases**:
- [x] `ph-1`: GET /groups/{id} endpoint implementation, database select
<!-- fdd-id-content -->

### Update Resource Group

- [x] **ID**: `fdd-resource-group-feature-group-management-req-update-group`

<!-- fdd-id-content -->
**Status**: ✅ IMPLEMENTED

**Description**: The system SHALL provide an endpoint to update resource group properties (name, external_id). The endpoint SHALL not allow parent changes (parent changes require move operation). The endpoint SHALL return 200 OK with updated group data on success, or 400/404 with RFC-9457 Problem Details on error.

**Implementation details**:
- API: PATCH /groups/{id} endpoint accepts JSON body with name (string, optional) and external_id (string, optional). Returns 200 OK with JSON body containing updated group. Returns 400 Bad Request if parent_id is provided in body. Returns 404 Not Found if group does not exist. All errors use RFC-9457 Problem Details format
- DB: UPDATE resource_groups SET name = COALESCE(?, name), external_id = COALESCE(?, external_id), updated_at = NOW() WHERE id = ? query updates group. SELECT queries verify group exists before update

**References**:
- [Application Service Updates Resource Group](#application-service-updates-resource-group)

**Implements**:
- `fdd-resource-group-feature-group-management-flow-update-group`

**Phases**:
- [x] `ph-1`: PATCH /groups/{id} endpoint implementation, database update
<!-- fdd-id-content -->

### Move Subtree

- [x] **ID**: `fdd-resource-group-feature-group-management-req-move-subtree`

<!-- fdd-id-content -->
**Status**: ✅ IMPLEMENTED

**Description**: The system SHALL provide an endpoint to move a subtree to a new parent. The endpoint SHALL detect and prevent cycles (reject if new parent is descendant). The endpoint SHALL validate parent-child type compatibility. The endpoint SHALL enforce hierarchy depth and width constraints. The endpoint SHALL rebuild Closure Table for the moved subtree. The endpoint SHALL return 200 OK on success, or 400/404 with RFC-9457 Problem Details on error.

**Implementation details**:
- API: POST /groups/{id}/move endpoint accepts JSON body with new_parent_id (string, optional, null for root). Returns 200 OK on successful move. Returns 400 Bad Request for cycle detection, type incompatibility, or constraint violations. Returns 404 Not Found if group or new parent not found. All errors use RFC-9457 Problem Details format
- DB: UPDATE resource_groups SET parent_id = ?, updated_at = NOW() WHERE id = ? query updates parent. DELETE FROM closure_table WHERE descendant_id IN (...) removes old paths. Rebuild closure_table entries for entire subtree using algorithm. All operations in transaction
- Cycle detection queries closure_table for descendants of group being moved. Type compatibility checked against allowed_parent_types. Depth and width constraints checked before move operation

**References**:
- [Application Service Moves Subtree](#application-service-moves-subtree)
- [Detect Cycle](#detect-cycle)
- [Validate Type Compatibility](#validate-type-compatibility)
- [Check Hierarchy Depth](#check-hierarchy-depth)
- [Check Hierarchy Width](#check-hierarchy-width)
- [Rebuild Closure Table Subtree](#rebuild-closure-table-subtree)

**Implements**:
- `fdd-resource-group-feature-group-management-flow-move-subtree`
- `fdd-resource-group-feature-group-management-algo-detect-cycle`
- `fdd-resource-group-feature-group-management-algo-validate-type-compatibility`
- `fdd-resource-group-feature-group-management-algo-check-depth`
- `fdd-resource-group-feature-group-management-algo-check-width`
- `fdd-resource-group-feature-group-management-algo-rebuild-closure-subtree`

**Phases**:
- [x] `ph-1`: POST /groups/{id}/move endpoint implementation, database update
- [x] `ph-2`: Type compatibility validation
- [x] `ph-3`: Cycle detection, hierarchy depth and width constraint enforcement
- [x] `ph-4`: Closure Table subtree rebuild
<!-- fdd-id-content -->

### Delete Resource Group

- [x] **ID**: `fdd-resource-group-feature-group-management-req-delete-group`

<!-- fdd-id-content -->
**Status**: ✅ IMPLEMENTED

**Description**: The system SHALL provide an endpoint to delete a resource group. The endpoint SHALL prevent deletion if group has children. The endpoint SHALL prevent deletion if group has active references (handled by reference-management feature). The endpoint SHALL delete Closure Table entries for the group. The endpoint SHALL return 204 No Content on success, or 409 Conflict/404 Not Found with RFC-9457 Problem Details on error.

**Implementation details**:
- API: DELETE /groups/{id} endpoint returns 204 No Content on successful deletion. Returns 409 Conflict if group has children or active references. Returns 404 Not Found if group does not exist. All errors use RFC-9457 Problem Details format
- DB: DELETE FROM closure_table WHERE ancestor_id = ? OR descendant_id = ? removes all closure entries. DELETE FROM resource_groups WHERE id = ? deletes group. SELECT COUNT(*) FROM resource_groups WHERE parent_id = ? checks for children. SELECT COUNT(*) FROM resource_group_references WHERE group_id = ? checks for references. All operations in transaction

**References**:
- [Application Service Deletes Resource Group](#application-service-deletes-resource-group)

**Implements**:
- `fdd-resource-group-feature-group-management-flow-delete-group`

**Phases**:
- [x] `ph-1`: DELETE /groups/{id} endpoint implementation, database delete, children check
- [x] `ph-4`: Closure Table cleanup on deletion
<!-- fdd-id-content -->

# Feature Design: Reference Management

## A. Feature Context

**Feature ID**: `fdd-resource-group-feature-reference-management`

**Status**: NOT_STARTED

### 1. Overview

This feature provides functionality for linking resource groups to external resources. It supports creating and deleting references, listing references for a group, and prevents deletion of groups with active references. References enable applications to track relationships between resource groups and external systems.

### 2. Purpose

The Reference Management feature enables applications to link resource groups to external resources and ensures data integrity by preventing deletion of groups with active references. Without this feature, applications cannot track external resource relationships or protect groups from accidental deletion when they are referenced by external systems.

### 3. Actors

- `fdd-resource-group-actor-application-service` - External applications that create and manage resource group references through the REST API

### 4. References

- Overall Design: [DESIGN.md](../../DESIGN.md)
- Dependencies: [feature-rest-api-foundation](../feature-rest-api-foundation/) `ph-2` (authentication middleware), [feature-group-management](../feature-group-management/) `ph-1` (group CRUD endpoints)

## B. Actor Flows (FDL)

### Application Service Creates Reference

- [ ] **ID**: `fdd-resource-group-feature-reference-management-flow-create-reference`

<!-- fdd-id-content -->
**Actor**: `fdd-resource-group-actor-application-service`

**Success Scenarios**:
- Application provides valid group ID and external resource information, receives 201 Created with reference data
- Application receives 404 Not Found for non-existent group

**Error Scenarios**:
- Group ID not found results in 404 Not Found
- Duplicate reference (same group_id, external_resource_id, external_resource_type) results in 409 Conflict
- Invalid external_resource_id or external_resource_type results in 400 Bad Request

**Steps**:
1. [ ] - `ph-1` - Application Service constructs HTTP request: POST /groups/{id}/references with JSON body (external_resource_id, external_resource_type) - `inst-construct-create-request`
2. [ ] - `ph-1` - API: HTTP request arrives at Axum HTTP server with Bearer token - `inst-receive-request`
3. [ ] - `ph-2` - Authentication middleware validates Bearer token and extracts application_id - `inst-authenticate`
4. [ ] - `ph-1` - Route handler extracts group ID from path parameter and JSON body - `inst-extract-params`
5. [ ] - `ph-1` - DB: SELECT * FROM resource_groups WHERE id = ? - `inst-db-select-group`
6. [ ] - `ph-1` - **IF** group not found - `inst-check-found`
   1. [ ] - `ph-2` - API: RETURN 404 Not Found with RFC-9457 Problem Details (type: "https://example.com/probs/not-found", detail: "Group not found: {id}") - `inst-return-not-found`
7. [ ] - `ph-1` - **ELSE** - `inst-group-found`
   1. [ ] - `ph-1` - Validate external_resource_id is not empty - `inst-validate-resource-id`
   2. [ ] - `ph-1` - **IF** external_resource_id is empty - `inst-check-resource-id`
      1. [ ] - `ph-2` - API: RETURN 400 Bad Request with RFC-9457 Problem Details (detail: "external_resource_id is required") - `inst-return-resource-id-error`
   3. [ ] - `ph-1` - **ELSE** - `inst-resource-id-valid`
      1. [ ] - `ph-1` - Validate external_resource_type is not empty - `inst-validate-resource-type`
      2. [ ] - `ph-1` - **IF** external_resource_type is empty - `inst-check-resource-type`
         1. [ ] - `ph-2` - API: RETURN 400 Bad Request with RFC-9457 Problem Details (detail: "external_resource_type is required") - `inst-return-resource-type-error`
      3. [ ] - `ph-1` - **ELSE** - `inst-resource-type-valid`
         1. [ ] - `ph-1` - DB: SELECT * FROM resource_group_references WHERE group_id = ? AND external_resource_id = ? AND external_resource_type = ? - `inst-db-check-duplicate`
         2. [ ] - `ph-1` - **IF** reference already exists - `inst-check-duplicate`
            1. [ ] - `ph-2` - API: RETURN 409 Conflict with RFC-9457 Problem Details (type: "https://example.com/probs/reference-already-exists", detail: "Reference already exists for this group and external resource") - `inst-return-duplicate-error`
         3. [ ] - `ph-1` - **ELSE** - `inst-no-duplicate`
            1. [ ] - `ph-1` - Generate UUID for new reference - `inst-generate-id`
            2. [ ] - `ph-1` - DB: INSERT INTO resource_group_references (id, group_id, external_resource_id, external_resource_type, created_at) VALUES (?, ?, ?, ?, NOW()) - `inst-db-insert-reference`
            3. [ ] - `ph-1` - DB: SELECT * FROM resource_group_references WHERE id = ? - `inst-db-select-created`
            4. [ ] - `ph-1` - API: RETURN 201 Created with Location header /groups/{id}/references/{reference_id} and JSON body with reference data - `inst-return-created`
<!-- fdd-id-content -->

### Application Service Lists References

- [ ] **ID**: `fdd-resource-group-feature-reference-management-flow-list-references`

<!-- fdd-id-content -->
**Actor**: `fdd-resource-group-actor-application-service`

**Success Scenarios**:
- Application provides valid group ID, receives 200 OK with list of references
- Application receives empty list for group with no references
- Application receives 404 Not Found for non-existent group

**Error Scenarios**:
- Group ID not found results in 404 Not Found

**Steps**:
1. [ ] - `ph-1` - Application Service constructs HTTP request: GET /groups/{id}/references - `inst-construct-list-request`
2. [ ] - `ph-1` - API: HTTP request arrives at Axum HTTP server with Bearer token - `inst-receive-request`
3. [ ] - `ph-2` - Authentication middleware validates Bearer token - `inst-authenticate`
4. [ ] - `ph-1` - Route handler extracts group ID from path parameter - `inst-extract-id`
5. [ ] - `ph-1` - DB: SELECT * FROM resource_groups WHERE id = ? - `inst-db-select-group`
6. [ ] - `ph-1` - **IF** group not found - `inst-check-found`
   1. [ ] - `ph-2` - API: RETURN 404 Not Found with RFC-9457 Problem Details (type: "https://example.com/probs/not-found", detail: "Group not found: {id}") - `inst-return-not-found`
7. [ ] - `ph-1` - **ELSE** - `inst-group-found`
   1. [ ] - `ph-1` - DB: SELECT * FROM resource_group_references WHERE group_id = ? ORDER BY created_at DESC - `inst-db-select-references`
   2. [ ] - `ph-1` - API: RETURN 200 OK with JSON body containing array of reference data - `inst-return-references`
<!-- fdd-id-content -->

### Application Service Deletes Reference

- [ ] **ID**: `fdd-resource-group-feature-reference-management-flow-delete-reference`

<!-- fdd-id-content -->
**Actor**: `fdd-resource-group-actor-application-service`

**Success Scenarios**:
- Application provides valid group ID and reference ID, receives 204 No Content
- Application receives 404 Not Found for non-existent group or reference

**Error Scenarios**:
- Group ID not found results in 404 Not Found
- Reference ID not found results in 404 Not Found

**Steps**:
1. [ ] - `ph-1` - Application Service constructs HTTP request: DELETE /groups/{id}/references/{reference_id} - `inst-construct-delete-request`
2. [ ] - `ph-1` - API: HTTP request arrives at Axum HTTP server with Bearer token - `inst-receive-request`
3. [ ] - `ph-2` - Authentication middleware validates Bearer token - `inst-authenticate`
4. [ ] - `ph-1` - Route handler extracts group ID and reference ID from path parameters - `inst-extract-params`
5. [ ] - `ph-1` - DB: SELECT * FROM resource_groups WHERE id = ? - `inst-db-select-group`
6. [ ] - `ph-1` - **IF** group not found - `inst-check-group-found`
   1. [ ] - `ph-2` - API: RETURN 404 Not Found with RFC-9457 Problem Details (type: "https://example.com/probs/not-found", detail: "Group not found: {id}") - `inst-return-group-not-found`
7. [ ] - `ph-1` - **ELSE** - `inst-group-found`
   1. [ ] - `ph-1` - DB: SELECT * FROM resource_group_references WHERE id = ? AND group_id = ? - `inst-db-select-reference`
   2. [ ] - `ph-1` - **IF** reference not found - `inst-check-reference-found`
      1. [ ] - `ph-2` - API: RETURN 404 Not Found with RFC-9457 Problem Details (type: "https://example.com/probs/not-found", detail: "Reference not found: {reference_id}") - `inst-return-reference-not-found`
   3. [ ] - `ph-1` - **ELSE** - `inst-reference-found`
      1. [ ] - `ph-1` - DB: DELETE FROM resource_group_references WHERE id = ? - `inst-db-delete-reference`
      2. [ ] - `ph-1` - API: RETURN 204 No Content - `inst-return-deleted`
<!-- fdd-id-content -->

### Application Service Checks References Before Deletion

- [ ] **ID**: `fdd-resource-group-feature-reference-management-flow-check-references-before-deletion`

<!-- fdd-id-content -->
**Actor**: `fdd-resource-group-actor-application-service`

**Success Scenarios**:
- Group deletion proceeds when no references exist
- Group deletion is prevented when references exist

**Error Scenarios**:
- Group has active references results in 409 Conflict (handled by group-management feature)

**Steps**:
1. [ ] - `ph-2` - Group Management feature calls reference check before deletion - `inst-group-deletion-initiated`
2. [ ] - `ph-2` - DB: SELECT COUNT(*) FROM resource_group_references WHERE group_id = ? - `inst-db-count-references`
3. [ ] - `ph-2` - **IF** count > 0 - `inst-check-references-exist`
   1. [ ] - `ph-2` - **RETURN** error: group has active references - `inst-return-has-references`
4. [ ] - `ph-2` - **ELSE** - `inst-no-references`
   1. [ ] - `ph-2` - **RETURN** success: no references, deletion allowed - `inst-return-no-references`
<!-- fdd-id-content -->

## C. Algorithms (FDL)

### Check Group Has References

- [ ] **ID**: `fdd-resource-group-feature-reference-management-algo-check-has-references`

<!-- fdd-id-content -->
**Input**: Group ID

**Output**: Boolean (true if group has references, false otherwise)

**Steps**:
1. [ ] - `ph-2` - DB: SELECT COUNT(*) FROM resource_group_references WHERE group_id = ? - `inst-db-count-references`
2. [ ] - `ph-2` - **IF** count > 0 - `inst-check-count`
   1. [ ] - `ph-2` - **RETURN** true - `inst-return-has-references`
3. [ ] - `ph-2` - **ELSE** - `inst-no-references`
   1. [ ] - `ph-2` - **RETURN** false - `inst-return-no-references`
<!-- fdd-id-content -->

## D. States (FDL)

### Reference State Machine

- [ ] **ID**: `fdd-resource-group-feature-reference-management-state-reference`

<!-- fdd-id-content -->
**States**: NOT_EXISTS, EXISTS, DELETED

**Initial State**: NOT_EXISTS

**Transitions**:
1. [ ] - `ph-1` - **FROM** NOT_EXISTS **TO** EXISTS **WHEN** reference is created via POST /groups/{id}/references - `inst-transition-create`
2. [ ] - `ph-1` - **FROM** EXISTS **TO** DELETED **WHEN** reference is deleted via DELETE /groups/{id}/references/{reference_id} - `inst-transition-delete`
<!-- fdd-id-content -->

### Group Reference State

- [ ] **ID**: `fdd-resource-group-feature-reference-management-state-group-references`

<!-- fdd-id-content -->
**States**: NO_REFERENCES, HAS_REFERENCES

**Initial State**: NO_REFERENCES

**Transitions**:
1. [ ] - `ph-1` - **FROM** NO_REFERENCES **TO** HAS_REFERENCES **WHEN** first reference is created for group - `inst-transition-first-reference`
2. [ ] - `ph-1` - **FROM** HAS_REFERENCES **TO** NO_REFERENCES **WHEN** last reference is deleted for group - `inst-transition-last-reference-deleted`
<!-- fdd-id-content -->

## E. Requirements

### Create Reference

- [ ] **ID**: `fdd-resource-group-feature-reference-management-req-create-reference`

<!-- fdd-id-content -->
**Status**: ⏳ NOT_STARTED

**Description**: The system SHALL provide an endpoint to create a reference linking a resource group to an external resource. The endpoint SHALL validate that the group exists. The endpoint SHALL prevent duplicate references (same group_id, external_resource_id, external_resource_type). The endpoint SHALL return 201 Created with Location header on success, or 400/404/409 with RFC-9457 Problem Details on error.

**Implementation details**:
- API: POST /groups/{id}/references endpoint accepts JSON body with external_resource_id (string, required) and external_resource_type (string, required). Returns 201 Created with Location: /groups/{id}/references/{reference_id} header and JSON body containing created reference. Returns 400 Bad Request for validation errors. Returns 404 Not Found if group not found. Returns 409 Conflict if reference already exists. All errors use RFC-9457 Problem Details format
- DB: INSERT INTO resource_group_references (id, group_id, external_resource_id, external_resource_type, created_at) VALUES (?, ?, ?, ?, NOW()). SELECT queries validate group exists and check for duplicate references. UNIQUE constraint on (group_id, external_resource_id, external_resource_type) prevents duplicates

**References**:
- [Application Service Creates Reference](#application-service-creates-reference)

**Implements**:
- `fdd-resource-group-feature-reference-management-flow-create-reference`

**Phases**:
- [ ] `ph-1`: POST /groups/{id}/references endpoint implementation, database insert, duplicate check
- [ ] `ph-2`: Authentication middleware integration, error handling
<!-- fdd-id-content -->

### List References

- [ ] **ID**: `fdd-resource-group-feature-reference-management-req-list-references`

<!-- fdd-id-content -->
**Status**: ⏳ NOT_STARTED

**Description**: The system SHALL provide an endpoint to list all references for a resource group. The endpoint SHALL return 200 OK with list of references on success, or 404 Not Found with RFC-9457 Problem Details if group does not exist.

**Implementation details**:
- API: GET /groups/{id}/references endpoint returns JSON array of reference data (id, group_id, external_resource_id, external_resource_type, created_at). Returns 404 Not Found with RFC-9457 Problem Details if group not found
- DB: SELECT * FROM resource_group_references WHERE group_id = ? ORDER BY created_at DESC query retrieves all references for a group

**References**:
- [Application Service Lists References](#application-service-lists-references)

**Implements**:
- `fdd-resource-group-feature-reference-management-flow-list-references`

**Phases**:
- [ ] `ph-1`: GET /groups/{id}/references endpoint implementation, database select
- [ ] `ph-2`: Authentication middleware integration
<!-- fdd-id-content -->

### Delete Reference

- [ ] **ID**: `fdd-resource-group-feature-reference-management-req-delete-reference`

<!-- fdd-id-content -->
**Status**: ⏳ NOT_STARTED

**Description**: The system SHALL provide an endpoint to delete a reference. The endpoint SHALL validate that both the group and reference exist. The endpoint SHALL return 204 No Content on success, or 404 Not Found with RFC-9457 Problem Details if group or reference does not exist.

**Implementation details**:
- API: DELETE /groups/{id}/references/{reference_id} endpoint returns 204 No Content on successful deletion. Returns 404 Not Found with RFC-9457 Problem Details if group or reference not found. All errors use RFC-9457 Problem Details format
- DB: DELETE FROM resource_group_references WHERE id = ? AND group_id = ? query deletes reference. SELECT queries verify group and reference exist before deletion

**References**:
- [Application Service Deletes Reference](#application-service-deletes-reference)

**Implements**:
- `fdd-resource-group-feature-reference-management-flow-delete-reference`

**Phases**:
- [ ] `ph-1`: DELETE /groups/{id}/references/{reference_id} endpoint implementation, database delete
- [ ] `ph-2`: Authentication middleware integration
<!-- fdd-id-content -->

### Prevent Group Deletion with Active References

- [ ] **ID**: `fdd-resource-group-feature-reference-management-req-prevent-deletion-with-references`

<!-- fdd-id-content -->
**Status**: ⏳ NOT_STARTED

**Description**: The system SHALL prevent deletion of resource groups that have active references. The group-management feature SHALL check for active references before allowing deletion. The system SHALL return 409 Conflict with RFC-9457 Problem Details when attempting to delete a group with active references.

**Implementation details**:
- API: Group Management feature DELETE /groups/{id} endpoint integrates reference check before deletion. When reference check returns that group has active references, endpoint returns 409 Conflict with RFC-9457 Problem Details (type: "https://example.com/probs/group-has-references", detail: "Cannot delete group: has active references"). This API behavior is implemented in group-management feature but depends on reference-management algorithm
- Integration: Group Management feature DELETE /groups/{id} endpoint calls reference check algorithm before deletion. SELECT COUNT(*) FROM resource_group_references WHERE group_id = ? query checks for active references. If count > 0, deletion is rejected with 409 Conflict
- DB: Reference check uses SELECT COUNT(*) FROM resource_group_references WHERE group_id = ? query. This check is performed by group-management feature before deletion

**References**:
- [Application Service Checks References Before Deletion](#application-service-checks-references-before-deletion)
- [Check Group Has References](#check-group-has-references)

**Implements**:
- `fdd-resource-group-feature-reference-management-flow-check-references-before-deletion`
- `fdd-resource-group-feature-reference-management-algo-check-has-references`

**Phases**:
- [ ] `ph-1`: Reference check algorithm implementation (SELECT COUNT query)
- [ ] `ph-2`: Reference check integration with group-management deletion endpoint
<!-- fdd-id-content -->

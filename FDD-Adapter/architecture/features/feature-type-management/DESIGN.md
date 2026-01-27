# Feature Design: Type Management

## A. Feature Context

**Feature ID**: `fdd-resource-group-feature-type-management`

**Status**: ✅ IMPLEMENTED

### 1. Overview

This feature provides CRUD operations for resource group types with validation and owner-based authorization. Resource group types define the schema and allowed parent-child relationships for resource groups. Types include a code (unique identifier), list of allowed parent types, and owner information.

### 2. Purpose

The Type Management feature enables applications to define and manage resource group types that control the structure and relationships in resource group hierarchies. Without type management, the system cannot validate parent-child relationships or enforce type constraints when creating resource groups.

### 3. Actors

- `fdd-resource-group-actor-application-service` - External applications that create and manage resource group types through the REST API

### 4. References

- Overall Design: [DESIGN.md](../../DESIGN.md)
- Dependencies: [feature-rest-api-foundation](../feature-rest-api-foundation/) `ph-2` (authentication middleware)

## B. Actor Flows (FDL)

### Application Service Creates Resource Group Type

- [x] **ID**: `fdd-resource-group-feature-type-management-flow-create-type`

<!-- fdd-id-content -->
**Actor**: `fdd-resource-group-actor-application-service`

**Success Scenarios**:
- Application provides valid type code and allowed parent types, receives 201 Created with type data
- Application receives 400 Bad Request with RFC-9457 details for validation errors

**Error Scenarios**:
- Duplicate type code results in 409 Conflict
- Invalid type code format results in 400 Bad Request
- Invalid parent type codes result in 400 Bad Request
- Unauthorized application results in 401 Unauthorized

**Steps**:
1. [ ] - `ph-1` - Application Service constructs HTTP request: POST /types with JSON body (code, allowed_parent_types) - `inst-construct-create-request` (client-side)
2. [x] - `ph-1` - API: HTTP request arrives at Axum HTTP server with Bearer token in Authorization header - `inst-receive-request`
3. [x] - `ph-2` - Authentication middleware validates Bearer token and extracts application_id - `inst-authenticate`
4. [x] - `ph-1` - Route handler receives request and extracts JSON body - `inst-extract-body`
5. [x] - `ph-2` - Validate type code format: length 1-63 characters, no spaces, case-insensitive - `inst-validate-code-format`
6. [x] - `ph-2` - **IF** type code format is invalid - `inst-check-code-format`
   1. [x] - `ph-3` - API: RETURN 400 Bad Request with RFC-9457 Problem Details (type: "https://example.com/probs/validation-error", detail: "Type code must be 1-63 characters with no spaces") - `inst-return-code-format-error`
7. [x] - `ph-2` - **ELSE** - `inst-code-format-valid`
   1. [x] - `ph-2` - Normalize type code to uppercase for uniqueness check - `inst-normalize-code`
   2. [x] - `ph-2` - DB: SELECT code FROM resource_group_types WHERE UPPER(code) = UPPER(?) - `inst-db-check-duplicate`
   3. [x] - `ph-2` - **IF** type code already exists (case-insensitive) - `inst-check-duplicate`
      1. [x] - `ph-3` - API: RETURN 409 Conflict with RFC-9457 Problem Details (type: "https://example.com/probs/type-already-exists", detail: "Type code already exists") - `inst-return-duplicate-error`
   4. [x] - `ph-2` - **ELSE** - `inst-no-duplicate`
      1. [x] - `ph-2` - **IF** allowed_parent_types is provided - `inst-check-parent-types`
         1. [x] - `ph-2` - **FOR EACH** parent_type_code in allowed_parent_types - `inst-for-each-parent`
            1. [x] - `ph-2` - DB: SELECT code FROM resource_group_types WHERE UPPER(code) = UPPER(?) - `inst-db-check-parent-exists`
            2. [x] - `ph-2` - **IF** parent type does not exist - `inst-check-parent-exists`
               1. [x] - `ph-3` - API: RETURN 400 Bad Request with RFC-9457 Problem Details (type: "https://example.com/probs/validation-error", detail: "Parent type does not exist: {parent_type_code}") - `inst-return-parent-not-found`
      2. [x] - `ph-2` - Set owner_id to application_id from authentication context - `inst-set-owner`
      3. [x] - `ph-2` - Set owner_type to "application" - `inst-set-owner-type`
      4. [x] - `ph-1` - DB: INSERT INTO resource_group_types (code, allowed_parent_types, owner_id, owner_type, created_at, updated_at) VALUES (?, ?, ?, ?, NOW(), NOW()) - `inst-db-insert-type`
      5. [x] - `ph-1` - DB: SELECT * FROM resource_group_types WHERE code = ? - `inst-db-select-created`
      6. [x] - `ph-1` - API: RETURN 201 Created with Location header /types/{code} and JSON body with type data - `inst-return-created`
<!-- fdd-id-content -->

### Application Service Retrieves Resource Group Type

- [x] **ID**: `fdd-resource-group-feature-type-management-flow-get-type`

<!-- fdd-id-content -->
**Actor**: `fdd-resource-group-actor-application-service`

**Success Scenarios**:
- Application provides valid type code, receives 200 OK with type data
- Application receives 404 Not Found for non-existent type

**Error Scenarios**:
- Type code not found results in 404 Not Found
- Unauthorized application results in 401 Unauthorized

**Steps**:
1. [ ] - `ph-1` - Application Service constructs HTTP request: GET /types/{code} - `inst-construct-get-request` (client-side)
2. [x] - `ph-1` - API: HTTP request arrives at Axum HTTP server with Bearer token - `inst-receive-request`
3. [x] - `ph-2` - Authentication middleware validates Bearer token - `inst-authenticate`
4. [x] - `ph-1` - Route handler extracts type code from path parameter - `inst-extract-code`
5. [x] - `ph-1` - DB: SELECT * FROM resource_group_types WHERE code = ? - `inst-db-select-type`
6. [x] - `ph-1` - **IF** type not found - `inst-check-found`
   1. [x] - `ph-3` - API: RETURN 404 Not Found with RFC-9457 Problem Details (type: "https://example.com/probs/not-found", detail: "Type not found: {code}") - `inst-return-not-found`
7. [x] - `ph-1` - **ELSE** - `inst-type-found`
   1. [x] - `ph-1` - API: RETURN 200 OK with JSON body containing type data (code, allowed_parent_types, owner_id, owner_type, created_at, updated_at) - `inst-return-type`
<!-- fdd-id-content -->

### Application Service Updates Resource Group Type

- [x] **ID**: `fdd-resource-group-feature-type-management-flow-update-type`

<!-- fdd-id-content -->
**Actor**: `fdd-resource-group-actor-application-service`

**Success Scenarios**:
- Application provides valid update data and is type owner, receives 200 OK with updated type data
- Application receives 403 Forbidden if not type owner

**Error Scenarios**:
- Not type owner results in 403 Forbidden
- Invalid parent type codes result in 400 Bad Request
- Type not found results in 404 Not Found

**Steps**:
1. [ ] - `ph-1` - Application Service constructs HTTP request: PATCH /types/{code} with JSON body (allowed_parent_types) - `inst-construct-update-request` (client-side)
2. [x] - `ph-1` - API: HTTP request arrives at Axum HTTP server with Bearer token - `inst-receive-request`
3. [x] - `ph-2` - Authentication middleware validates Bearer token and extracts application_id - `inst-authenticate`
4. [x] - `ph-1` - Route handler extracts type code from path parameter and JSON body - `inst-extract-params`
5. [x] - `ph-1` - DB: SELECT * FROM resource_group_types WHERE code = ? - `inst-db-select-type`
6. [x] - `ph-1` - **IF** type not found - `inst-check-found`
   1. [x] - `ph-3` - API: RETURN 404 Not Found with RFC-9457 Problem Details - `inst-return-not-found`
7. [x] - `ph-1` - **ELSE** - `inst-type-found`
   1. [x] - `ph-2` - **IF** application_id != type.owner_id - `inst-check-owner`
      1. [x] - `ph-3` - API: RETURN 403 Forbidden with RFC-9457 Problem Details (type: "https://example.com/probs/forbidden", detail: "Only type owner can modify type") - `inst-return-forbidden`
   2. [x] - `ph-2` - **ELSE** - `inst-is-owner`
      1. [x] - `ph-2` - **IF** allowed_parent_types is provided - `inst-check-parent-types`
         1. [x] - `ph-2` - **FOR EACH** parent_type_code in allowed_parent_types - `inst-for-each-parent`
            1. [x] - `ph-2` - DB: SELECT code FROM resource_group_types WHERE UPPER(code) = UPPER(?) - `inst-db-check-parent-exists`
            2. [x] - `ph-2` - **IF** parent type does not exist - `inst-check-parent-exists`
               1. [x] - `ph-3` - API: RETURN 400 Bad Request with RFC-9457 Problem Details (detail: "Parent type does not exist: {parent_type_code}") - `inst-return-parent-not-found`
      2. [x] - `ph-1` - DB: UPDATE resource_group_types SET allowed_parent_types = ?, updated_at = NOW() WHERE code = ? - `inst-db-update-type`
      3. [x] - `ph-1` - DB: SELECT * FROM resource_group_types WHERE code = ? - `inst-db-select-updated`
      4. [x] - `ph-1` - API: RETURN 200 OK with JSON body containing updated type data - `inst-return-updated`
<!-- fdd-id-content -->

### Application Service Deletes Resource Group Type

- [x] **ID**: `fdd-resource-group-feature-type-management-flow-delete-type`

<!-- fdd-id-content -->
**Actor**: `fdd-resource-group-actor-application-service`

**Success Scenarios**:
- Application is type owner and no groups of this type exist, receives 204 No Content
- Application receives 403 Forbidden if not type owner
- Application receives 409 Conflict if groups of this type exist

**Error Scenarios**:
- Not type owner results in 403 Forbidden
- Groups of this type exist results in 409 Conflict
- Type not found results in 404 Not Found

**Steps**:
1. [ ] - `ph-1` - Application Service constructs HTTP request: DELETE /types/{code} - `inst-construct-delete-request` (client-side)
2. [x] - `ph-1` - API: HTTP request arrives at Axum HTTP server with Bearer token - `inst-receive-request`
3. [x] - `ph-2` - Authentication middleware validates Bearer token and extracts application_id - `inst-authenticate`
4. [x] - `ph-1` - Route handler extracts type code from path parameter - `inst-extract-code`
5. [x] - `ph-1` - DB: SELECT * FROM resource_group_types WHERE code = ? - `inst-db-select-type`
6. [x] - `ph-1` - **IF** type not found - `inst-check-found`
   1. [x] - `ph-3` - API: RETURN 404 Not Found with RFC-9457 Problem Details - `inst-return-not-found`
7. [x] - `ph-1` - **ELSE** - `inst-type-found`
   1. [x] - `ph-2` - **IF** application_id != type.owner_id - `inst-check-owner`
      1. [x] - `ph-3` - API: RETURN 403 Forbidden with RFC-9457 Problem Details (detail: "Only type owner can delete type") - `inst-return-forbidden`
   2. [x] - `ph-2` - **ELSE** - `inst-is-owner`
      1. [x] - `ph-1` - DB: SELECT COUNT(*) FROM resource_groups WHERE type_code = ? - `inst-db-check-groups-exist`
      2. [x] - `ph-1` - **IF** count > 0 - `inst-check-groups-exist`
         1. [x] - `ph-3` - API: RETURN 409 Conflict with RFC-9457 Problem Details (type: "https://example.com/probs/type-in-use", detail: "Cannot delete type: groups of this type exist") - `inst-return-conflict`
      3. [x] - `ph-1` - **ELSE** - `inst-no-groups`
         1. [x] - `ph-1` - DB: DELETE FROM resource_group_types WHERE code = ? - `inst-db-delete-type`
         2. [x] - `ph-1` - API: RETURN 204 No Content - `inst-return-deleted`
<!-- fdd-id-content -->

### Application Service Lists Resource Group Types

- [x] **ID**: `fdd-resource-group-feature-type-management-flow-list-types`

<!-- fdd-id-content -->
**Actor**: `fdd-resource-group-actor-application-service`

**Success Scenarios**:
- Application receives 200 OK with JSON array of all types

**Error Scenarios**:
- Unauthorized application results in 401 Unauthorized

**Steps**:
1. [ ] - `ph-1` - Application Service constructs HTTP request: GET /types - `inst-construct-list-request` (client-side)
2. [x] - `ph-1` - API: HTTP request arrives at Axum HTTP server with Bearer token - `inst-receive-request`
3. [x] - `ph-2` - Authentication middleware validates Bearer token - `inst-authenticate`
4. [x] - `ph-1` - Route handler processes list request - `inst-process-list`
5. [x] - `ph-1` - DB: SELECT * FROM resource_group_types ORDER BY code - `inst-db-select-all`
6. [x] - `ph-1` - API: RETURN 200 OK with JSON array containing all type data - `inst-return-list`
<!-- fdd-id-content -->

## C. Algorithms (FDL)

### Validate Type Code Format

- [x] **ID**: `fdd-resource-group-feature-type-management-algo-validate-code-format`

<!-- fdd-id-content -->
**Input**: Type code string

**Output**: Validation result (valid or error message)

**Steps**:
1. [x] - `ph-2` - **IF** type code is empty - `inst-check-empty`
   1. [x] - `ph-2` - **RETURN** error: "Type code is required" - `inst-return-empty-error`
2. [x] - `ph-2` - **IF** type code length < 1 - `inst-check-min-length`
   1. [x] - `ph-2` - **RETURN** error: "Type code must be at least 1 character" - `inst-return-min-length-error`
3. [x] - `ph-2` - **IF** type code length > 63 - `inst-check-max-length`
   1. [x] - `ph-2` - **RETURN** error: "Type code must be at most 63 characters" - `inst-return-max-length-error`
4. [x] - `ph-2` - **IF** type code contains whitespace characters - `inst-check-whitespace`
   1. [x] - `ph-2` - **RETURN** error: "Type code must not contain spaces" - `inst-return-whitespace-error`
5. [x] - `ph-2` - **RETURN** valid - `inst-return-valid`
<!-- fdd-id-content -->

### Check Type Ownership

- [x] **ID**: `fdd-resource-group-feature-type-management-algo-check-ownership`

<!-- fdd-id-content -->
**Input**: Type code, application_id from authentication context

**Output**: Boolean (true if owner, false otherwise)

**Steps**:
1. [x] - `ph-2` - DB: SELECT owner_id FROM resource_group_types WHERE code = ? - `inst-db-select-owner`
2. [x] - `ph-2` - **IF** type not found - `inst-check-found`
   1. [x] - `ph-2` - **RETURN** false - `inst-return-not-found`
3. [x] - `ph-2` - **IF** owner_id == application_id - `inst-check-match`
   1. [x] - `ph-2` - **RETURN** true - `inst-return-is-owner`
4. [x] - `ph-2` - **ELSE** - `inst-not-owner`
   1. [x] - `ph-2` - **RETURN** false - `inst-return-not-owner`
<!-- fdd-id-content -->

### Validate Parent Types

- [x] **ID**: `fdd-resource-group-feature-type-management-algo-validate-parent-types`

<!-- fdd-id-content -->
**Input**: Array of parent type codes

**Output**: Validation result (valid or error message with invalid type code)

**Steps**:
1. [x] - `ph-2` - **IF** allowed_parent_types is empty array - `inst-check-empty`
   1. [x] - `ph-2` - **RETURN** valid (empty array is allowed) - `inst-return-valid-empty`
2. [x] - `ph-2` - **FOR EACH** parent_type_code in allowed_parent_types - `inst-for-each-parent`
   1. [x] - `ph-2` - Validate parent_type_code format using `fdd-resource-group-feature-type-management-algo-validate-code-format` - `inst-validate-parent-format`
   2. [x] - `ph-2` - **IF** parent type code format is invalid - `inst-check-parent-format`
      1. [x] - `ph-2` - **RETURN** error: "Invalid parent type code format: {parent_type_code}" - `inst-return-parent-format-error`
   3. [x] - `ph-2` - DB: SELECT code FROM resource_group_types WHERE UPPER(code) = UPPER(?) - `inst-db-check-parent-exists`
   4. [x] - `ph-2` - **IF** parent type does not exist - `inst-check-parent-exists`
      1. [x] - `ph-2` - **RETURN** error: "Parent type does not exist: {parent_type_code}" - `inst-return-parent-not-found-error`
3. [x] - `ph-2` - **RETURN** valid - `inst-return-valid`
<!-- fdd-id-content -->

### Check Type In Use

- [x] **ID**: `fdd-resource-group-feature-type-management-algo-check-type-in-use`

<!-- fdd-id-content -->
**Input**: Type code

**Output**: Boolean (true if type has groups, false otherwise)

**Steps**:
1. [x] - `ph-1` - DB: SELECT COUNT(*) FROM resource_groups WHERE type_code = ? - `inst-db-count-groups`
2. [x] - `ph-1` - **IF** count > 0 - `inst-check-count`
   1. [x] - `ph-1` - **RETURN** true - `inst-return-in-use`
3. [x] - `ph-1` - **ELSE** - `inst-not-in-use`
   1. [x] - `ph-1` - **RETURN** false - `inst-return-not-in-use`
<!-- fdd-id-content -->

## D. States (FDL)

### Resource Group Type State Machine

- [ ] **ID**: `fdd-resource-group-feature-type-management-state-type`

<!-- fdd-id-content -->
**States**: NOT_EXISTS, EXISTS, IN_USE

**Initial State**: NOT_EXISTS

**Transitions**:
1. [ ] - `ph-1` - **FROM** NOT_EXISTS **TO** EXISTS **WHEN** type is created via POST /types - `inst-transition-create`
2. [ ] - `ph-1` - **FROM** EXISTS **TO** IN_USE **WHEN** first resource group of this type is created - `inst-transition-first-group`
3. [ ] - `ph-1` - **FROM** EXISTS **TO** NOT_EXISTS **WHEN** type is deleted via DELETE /types (only if not IN_USE) - `inst-transition-delete`
4. [ ] - `ph-1` - **FROM** IN_USE **TO** EXISTS **WHEN** last resource group of this type is deleted - `inst-transition-last-group-deleted`
<!-- fdd-id-content -->

## E. Requirements

### Create Resource Group Type

- [x] **ID**: `fdd-resource-group-feature-type-management-req-create-type`

<!-- fdd-id-content -->
**Status**: ✅ IMPLEMENTED

**Description**: The system SHALL provide an endpoint to create resource group types. The endpoint SHALL validate type code format (1-63 characters, no spaces, case-insensitive unique). The endpoint SHALL validate that all parent types exist. The endpoint SHALL set the owner to the authenticated application. The endpoint SHALL return 201 Created with Location header on success, or 400/409 with RFC-9457 Problem Details on error.

**Implementation details**:
- API: POST /types endpoint accepts JSON body with code (string, required) and allowed_parent_types (array of strings, optional). Returns 201 Created with Location: /types/{code} header and JSON body containing created type. Returns 400 Bad Request for validation errors. Returns 409 Conflict for duplicate type code. All errors use RFC-9457 Problem Details format
- DB: INSERT INTO resource_group_types (code, allowed_parent_types, owner_id, owner_type, created_at, updated_at) VALUES (?, ?, ?, 'application', NOW(), NOW()). SELECT queries check for duplicate codes using UPPER(code) comparison. SELECT queries validate parent types exist before insert
- Type code is stored as provided (case-sensitive) but uniqueness check is case-insensitive
- Owner is set from authentication context (application_id from Bearer token)

**References**:
- [Application Service Creates Resource Group Type](#application-service-creates-resource-group-type)
- [Validate Type Code Format](#validate-type-code-format)
- [Validate Parent Types](#validate-parent-types)

**Implements**:
- `fdd-resource-group-feature-type-management-flow-create-type`
- `fdd-resource-group-feature-type-management-algo-validate-code-format`
- `fdd-resource-group-feature-type-management-algo-validate-parent-types`

**Phases**:
- [x] `ph-1`: POST /types endpoint implementation, database insert
- [x] `ph-2`: Type code format validation, parent type validation, owner assignment
<!-- fdd-id-content -->

### Retrieve Resource Group Type

- [x] **ID**: `fdd-resource-group-feature-type-management-req-get-type`

<!-- fdd-id-content -->
**Status**: ✅ IMPLEMENTED

**Description**: The system SHALL provide an endpoint to retrieve a resource group type by code. The endpoint SHALL return 200 OK with type data on success, or 404 Not Found with RFC-9457 Problem Details if type does not exist.

**Implementation details**:
- API: GET /types/{code} endpoint returns JSON body with type data (code, allowed_parent_types, owner_id, owner_type, created_at, updated_at). Returns 404 Not Found with RFC-9457 Problem Details if type not found
- DB: SELECT * FROM resource_group_types WHERE code = ? query retrieves type by exact code match

**References**:
- [Application Service Retrieves Resource Group Type](#application-service-retrieves-resource-group-type)

**Implements**:
- `fdd-resource-group-feature-type-management-flow-get-type`

**Phases**:
- [x] `ph-1`: GET /types/{code} endpoint implementation, database select
<!-- fdd-id-content -->

### Update Resource Group Type

- [x] **ID**: `fdd-resource-group-feature-type-management-req-update-type`

<!-- fdd-id-content -->
**Status**: ✅ IMPLEMENTED

**Description**: The system SHALL provide an endpoint to update resource group type properties. The endpoint SHALL only allow updates by the type owner. The endpoint SHALL validate that all parent types exist. The endpoint SHALL return 200 OK with updated type data on success, or 403 Forbidden/400 Bad Request/404 Not Found with RFC-9457 Problem Details on error.

**Implementation details**:
- API: PATCH /types/{code} endpoint accepts JSON body with allowed_parent_types (array of strings, optional). Returns 200 OK with JSON body containing updated type. Returns 403 Forbidden if requester is not type owner. Returns 400 Bad Request for validation errors. Returns 404 Not Found if type does not exist. All errors use RFC-9457 Problem Details format
- DB: UPDATE resource_group_types SET allowed_parent_types = ?, updated_at = NOW() WHERE code = ? query updates type. SELECT queries verify type exists and check ownership before update. SELECT queries validate parent types exist before update
- Only type owner (owner_id matches application_id from authentication) can update type

**References**:
- [Application Service Updates Resource Group Type](#application-service-updates-resource-group-type)
- [Check Type Ownership](#check-type-ownership)
- [Validate Parent Types](#validate-parent-types)

**Implements**:
- `fdd-resource-group-feature-type-management-flow-update-type`
- `fdd-resource-group-feature-type-management-algo-check-ownership`
- `fdd-resource-group-feature-type-management-algo-validate-parent-types`

**Phases**:
- [x] `ph-1`: PATCH /types/{code} endpoint implementation, database update
- [x] `ph-2`: Ownership validation, parent type validation
<!-- fdd-id-content -->

### Delete Resource Group Type

- [x] **ID**: `fdd-resource-group-feature-type-management-req-delete-type`

<!-- fdd-id-content -->
**Status**: ✅ IMPLEMENTED

**Description**: The system SHALL provide an endpoint to delete a resource group type. The endpoint SHALL only allow deletion by the type owner. The endpoint SHALL prevent deletion if groups of this type exist. The endpoint SHALL return 204 No Content on success, or 403 Forbidden/409 Conflict/404 Not Found with RFC-9457 Problem Details on error.

**Implementation details**:
- API: DELETE /types/{code} endpoint returns 204 No Content on successful deletion. Returns 403 Forbidden if requester is not type owner. Returns 409 Conflict if groups of this type exist. Returns 404 Not Found if type does not exist. All errors use RFC-9457 Problem Details format
- DB: DELETE FROM resource_group_types WHERE code = ? query deletes type. SELECT COUNT(*) FROM resource_groups WHERE type_code = ? query checks if type is in use before deletion. SELECT queries verify type exists and check ownership before deletion
- Only type owner can delete type. Type cannot be deleted if any resource groups reference it

**References**:
- [Application Service Deletes Resource Group Type](#application-service-deletes-resource-group-type)
- [Check Type Ownership](#check-type-ownership)
- [Check Type In Use](#check-type-in-use)

**Implements**:
- `fdd-resource-group-feature-type-management-flow-delete-type`
- `fdd-resource-group-feature-type-management-algo-check-ownership`
- `fdd-resource-group-feature-type-management-algo-check-type-in-use`

**Phases**:
- [x] `ph-1`: DELETE /types/{code} endpoint implementation, database delete, type in-use check
- [x] `ph-2`: Ownership validation
<!-- fdd-id-content -->

### List Resource Group Types

- [x] **ID**: `fdd-resource-group-feature-type-management-req-list-types`

<!-- fdd-id-content -->
**Status**: ✅ IMPLEMENTED

**Description**: The system SHALL provide an endpoint to list all resource group types. The endpoint SHALL return 200 OK with JSON array containing all types ordered by code.

**Implementation details**:
- API: GET /types endpoint returns JSON array with all type data (code, allowed_parent_types, owner_id, owner_type, created_at, updated_at). Types ordered by code ascending
- DB: SELECT * FROM resource_group_types ORDER BY code query retrieves all types

**References**:
- [Application Service Lists Resource Group Types](#application-service-lists-resource-group-types)

**Implements**:
- `fdd-resource-group-feature-type-management-flow-list-types`

**Phases**:
- [x] `ph-1`: GET /types endpoint implementation, database select all
<!-- fdd-id-content -->

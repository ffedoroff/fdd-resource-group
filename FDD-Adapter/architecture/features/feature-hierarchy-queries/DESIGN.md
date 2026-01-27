# Feature Design: Hierarchy Queries

## A. Feature Context

**Feature ID**: `fdd-resource-group-feature-hierarchy-queries`

**Status**: IMPLEMENTED

### 1. Overview

This feature provides efficient ancestor and descendant queries using the Closure Table pattern. Queries support configurable depth and width constraints and return results ordered by depth. The feature leverages the Closure Table maintained by the group-management feature to enable fast hierarchy traversal.

### 2. Purpose

The Hierarchy Queries feature enables applications to efficiently query hierarchical relationships between resource groups. Without this feature, applications cannot retrieve ancestor or descendant groups, limiting the ability to traverse and analyze hierarchy structures. This feature is essential for understanding group relationships and building hierarchy-aware applications.

### 3. Actors

- `fdd-resource-group-actor-application-service` - External applications that query resource group hierarchies through the REST API

### 4. References

- Overall Design: [DESIGN.md](../../DESIGN.md)
- Dependencies: [feature-rest-api-foundation](../feature-rest-api-foundation/) `ph-2` (authentication middleware), [feature-group-management](../feature-group-management/) `ph-4` (Closure Table maintenance)

## B. Actor Flows (FDL)

### Application Service Queries Ancestors

- [x] **ID**: `fdd-resource-group-feature-hierarchy-queries-flow-query-ancestors`

<!-- fdd-id-content -->
**Actor**: `fdd-resource-group-actor-application-service`

**Success Scenarios**:
- Application provides valid group ID, receives 200 OK with list of ancestor groups ordered by depth
- Application receives empty list for root group (no ancestors)
- Application receives 404 Not Found for non-existent group

**Error Scenarios**:
- Group ID not found results in 404 Not Found
- Invalid max_depth parameter results in 400 Bad Request

**Steps**:
1. [x] - `ph-1` - Application Service constructs HTTP request: GET /groups/{id}/ancestors?max_depth={max_depth} - `inst-construct-ancestors-request`
2. [x] - `ph-1` - API: HTTP request arrives at Axum HTTP server with Bearer token - `inst-receive-request`
3. [x] - `ph-2` - Authentication middleware validates Bearer token - `inst-authenticate`
4. [x] - `ph-1` - Route handler extracts group ID from path parameter and optional max_depth from query parameter - `inst-extract-params`
5. [x] - `ph-1` - DB: SELECT * FROM resource_groups WHERE id = ? - `inst-db-select-group`
6. [x] - `ph-1` - **IF** group not found - `inst-check-found`
   1. [x] - `ph-3` - API: RETURN 404 Not Found with RFC-9457 Problem Details (type: "https://example.com/probs/not-found", detail: "Group not found: {id}") - `inst-return-not-found`
7. [x] - `ph-1` - **ELSE** - `inst-group-found`
   1. [x] - `ph-3` - **IF** max_depth is provided - `inst-check-max-depth`
      1. [x] - `ph-3` - Validate max_depth is positive integer - `inst-validate-max-depth`
      2. [x] - `ph-3` - **IF** max_depth is invalid - `inst-check-max-depth-valid`
         1. [x] - `ph-3` - API: RETURN 400 Bad Request with RFC-9457 Problem Details (detail: "max_depth must be a positive integer") - `inst-return-max-depth-error`
      3. [x] - `ph-3` - **ELSE** - `inst-max-depth-valid`
         1. [x] - `ph-1` - DB: SELECT g.*, ct.depth FROM resource_groups g JOIN closure_table ct ON g.id = ct.ancestor_id WHERE ct.descendant_id = ? AND ct.depth > 0 AND ct.depth <= ? ORDER BY ct.depth ASC - `inst-db-query-ancestors-with-depth`
   2. [x] - `ph-3` - **ELSE** (no max_depth constraint) - `inst-no-max-depth`
      1. [x] - `ph-1` - DB: SELECT g.*, ct.depth FROM resource_groups g JOIN closure_table ct ON g.id = ct.ancestor_id WHERE ct.descendant_id = ? AND ct.depth > 0 ORDER BY ct.depth ASC - `inst-db-query-ancestors`
   3. [x] - `ph-1` - API: RETURN 200 OK with JSON body containing array of ancestor groups with depth field - `inst-return-ancestors`
<!-- fdd-id-content -->

### Application Service Queries Descendants

- [x] **ID**: `fdd-resource-group-feature-hierarchy-queries-flow-query-descendants`

<!-- fdd-id-content -->
**Actor**: `fdd-resource-group-actor-application-service`

**Success Scenarios**:
- Application provides valid group ID, receives 200 OK with list of descendant groups ordered by depth
- Application receives empty list for leaf group (no descendants)
- Application receives 404 Not Found for non-existent group

**Error Scenarios**:
- Group ID not found results in 404 Not Found
- Invalid max_depth or max_width parameter results in 400 Bad Request

**Steps**:
1. [x] - `ph-2` - Application Service constructs HTTP request: GET /groups/{id}/descendants?max_depth={max_depth}&max_width={max_width} - `inst-construct-descendants-request`
2. [x] - `ph-2` - API: HTTP request arrives at Axum HTTP server with Bearer token - `inst-receive-request`
3. [x] - `ph-2` - Authentication middleware validates Bearer token - `inst-authenticate`
4. [x] - `ph-2` - Route handler extracts group ID from path parameter and optional max_depth, max_width from query parameters - `inst-extract-params`
5. [x] - `ph-2` - DB: SELECT * FROM resource_groups WHERE id = ? - `inst-db-select-group`
6. [x] - `ph-2` - **IF** group not found - `inst-check-found`
   1. [x] - `ph-3` - API: RETURN 404 Not Found with RFC-9457 Problem Details (type: "https://example.com/probs/not-found", detail: "Group not found: {id}") - `inst-return-not-found`
7. [x] - `ph-2` - **ELSE** - `inst-group-found`
   1. [x] - `ph-3` - **IF** max_depth is provided - `inst-check-max-depth`
      1. [x] - `ph-3` - Validate max_depth is positive integer - `inst-validate-max-depth`
      2. [x] - `ph-3` - **IF** max_depth is invalid - `inst-check-max-depth-valid`
         1. [x] - `ph-3` - API: RETURN 400 Bad Request with RFC-9457 Problem Details (detail: "max_depth must be a positive integer") - `inst-return-max-depth-error`
   2. [x] - `ph-3` - **IF** max_width is provided - `inst-check-max-width`
      1. [x] - `ph-3` - Validate max_width is positive integer - `inst-validate-max-width`
      2. [x] - `ph-3` - **IF** max_width is invalid - `inst-check-max-width-valid`
         1. [x] - `ph-3` - API: RETURN 400 Bad Request with RFC-9457 Problem Details (detail: "max_width must be a positive integer") - `inst-return-max-width-error`
   3. [x] - `ph-2` - Build query with depth constraint using `fdd-resource-group-feature-hierarchy-queries-algo-apply-depth-constraint` - `inst-apply-depth-constraint`
   4. [x] - `ph-3` - Apply width constraint using `fdd-resource-group-feature-hierarchy-queries-algo-apply-width-constraint` - `inst-apply-width-constraint`
   5. [x] - `ph-2` - DB: SELECT g.*, ct.depth FROM resource_groups g JOIN closure_table ct ON g.id = ct.descendant_id WHERE ct.ancestor_id = ? AND ct.depth > 0 [depth filter] [width filter] ORDER BY ct.depth ASC - `inst-db-query-descendants`
   6. [x] - `ph-2` - API: RETURN 200 OK with JSON body containing array of descendant groups with depth field - `inst-return-descendants`
<!-- fdd-id-content -->

## C. Algorithms (FDL)

### Apply Depth Constraint to Query

- [x] **ID**: `fdd-resource-group-feature-hierarchy-queries-algo-apply-depth-constraint`

<!-- fdd-id-content -->
**Input**: Query builder, max_depth (optional integer)

**Output**: Modified query builder with depth filter

**Steps**:
1. [x] - `ph-3` - **IF** max_depth is provided - `inst-check-max-depth-provided`
   1. [x] - `ph-3` - Add WHERE clause: ct.depth <= max_depth - `inst-add-depth-filter`
2. [x] - `ph-3` - **ELSE** - `inst-no-depth-constraint`
   1. [x] - `ph-3` - No depth filter applied - `inst-skip-depth-filter`
3. [x] - `ph-3` - **RETURN** query builder - `inst-return-query`
<!-- fdd-id-content -->

### Apply Width Constraint to Query

- [x] **ID**: `fdd-resource-group-feature-hierarchy-queries-algo-apply-width-constraint`

<!-- fdd-id-content -->
**Input**: Query results (or query builder), max_width (optional integer)

**Output**: Filtered results respecting width constraint

**Steps**:
1. [x] - `ph-3` - **IF** max_width is not provided - `inst-check-max-width-provided`
   1. [x] - `ph-3` - **RETURN** results without filtering - `inst-return-unfiltered`
2. [x] - `ph-3` - **ELSE** - `inst-width-provided`
   1. [x] - `ph-3` - Group results by depth level - `inst-group-by-depth`
   2. [x] - `ph-3` - **FOR EACH** depth level - `inst-for-each-depth`
      1. [x] - `ph-3` - **IF** count of groups at this depth > max_width - `inst-check-width-violation`
         1. [x] - `ph-3` - Limit groups at this depth to max_width (select first max_width by some ordering, e.g., by id) - `inst-limit-width`
   3. [x] - `ph-3` - **RETURN** filtered results - `inst-return-filtered`
<!-- fdd-id-content -->

## D. States (FDL)

### Hierarchy Query State

- [x] **ID**: `fdd-resource-group-feature-hierarchy-queries-state-query`

<!-- fdd-id-content -->
**States**: NO_RESULTS, HAS_RESULTS, CONSTRAINED_RESULTS

**Initial State**: NO_RESULTS

**Transitions**:
1. [x] - `ph-1` - **FROM** NO_RESULTS **TO** HAS_RESULTS **WHEN** query returns ancestor/descendant groups - `inst-transition-has-results`
2. [x] - `ph-3` - **FROM** HAS_RESULTS **TO** CONSTRAINED_RESULTS **WHEN** depth or width constraints are applied - `inst-transition-constrained`
3. [x] - `ph-1` - **FROM** HAS_RESULTS **TO** NO_RESULTS **WHEN** query returns empty result set - `inst-transition-no-results`
<!-- fdd-id-content -->

## E. Requirements

### Query Ancestors

- [x] **ID**: `fdd-resource-group-feature-hierarchy-queries-req-query-ancestors`

<!-- fdd-id-content -->
**Status**: ✅ IMPLEMENTED

**Description**: The system SHALL provide an endpoint to query all ancestors of a resource group. The endpoint SHALL use Closure Table for efficient queries. The endpoint SHALL support optional max_depth constraint. The endpoint SHALL return results ordered by depth (ascending). The endpoint SHALL return 200 OK with list of ancestor groups on success, or 404 Not Found with RFC-9457 Problem Details if group does not exist.

**Implementation details**:
- API: GET /groups/{id}/ancestors endpoint accepts optional query parameter max_depth (positive integer). Returns 200 OK with JSON array of ancestor groups, each including depth field. Returns 404 Not Found with RFC-9457 Problem Details if group not found. Returns 400 Bad Request if max_depth is invalid
- DB: SELECT g.*, ct.depth FROM resource_groups g JOIN closure_table ct ON g.id = ct.ancestor_id WHERE ct.descendant_id = ? AND ct.depth > 0 [AND ct.depth <= max_depth] ORDER BY ct.depth ASC. Query uses Closure Table for efficient ancestor traversal. Depth filter applied when max_depth provided

**References**:
- [Application Service Queries Ancestors](#application-service-queries-ancestors)

**Implements**:
- `fdd-resource-group-feature-hierarchy-queries-flow-query-ancestors`

**Phases**:
- [x] `ph-1`: GET /groups/{id}/ancestors endpoint implementation, Closure Table query
- [x] `ph-2`: Authentication middleware integration
- [x] `ph-3`: max_depth constraint validation and application
<!-- fdd-id-content -->

### Query Descendants

- [x] **ID**: `fdd-resource-group-feature-hierarchy-queries-req-query-descendants`

<!-- fdd-id-content -->
**Status**: ✅ IMPLEMENTED

**Description**: The system SHALL provide an endpoint to query all descendants of a resource group. The endpoint SHALL use Closure Table for efficient queries. The endpoint SHALL support optional max_depth and max_width constraints. The endpoint SHALL return results ordered by depth (ascending). The endpoint SHALL return 200 OK with list of descendant groups on success, or 404 Not Found with RFC-9457 Problem Details if group does not exist.

**Implementation details**:
- API: GET /groups/{id}/descendants endpoint accepts optional query parameters max_depth (positive integer) and max_width (positive integer). Returns 200 OK with JSON array of descendant groups, each including depth field. Returns 404 Not Found with RFC-9457 Problem Details if group not found. Returns 400 Bad Request if max_depth or max_width is invalid
- DB: SELECT g.*, ct.depth FROM resource_groups g JOIN closure_table ct ON g.id = ct.descendant_id WHERE ct.ancestor_id = ? AND ct.depth > 0 [AND ct.depth <= max_depth] ORDER BY ct.depth ASC. Query uses Closure Table for efficient descendant traversal. Depth filter applied in SQL when max_depth provided. Width constraint applied in application layer by grouping results by depth and limiting each depth level

**References**:
- [Application Service Queries Descendants](#application-service-queries-descendants)
- [Apply Depth Constraint to Query](#apply-depth-constraint-to-query)
- [Apply Width Constraint to Query](#apply-width-constraint-to-query)

**Implements**:
- `fdd-resource-group-feature-hierarchy-queries-flow-query-descendants`
- `fdd-resource-group-feature-hierarchy-queries-algo-apply-depth-constraint`
- `fdd-resource-group-feature-hierarchy-queries-algo-apply-width-constraint`

**Phases**:
- [x] `ph-1`: GET /groups/{id}/descendants endpoint implementation, Closure Table query
- [x] `ph-2`: Authentication middleware integration
- [x] `ph-3`: max_depth and max_width constraint validation and application
<!-- fdd-id-content -->

# Features: resource-group

**Status Overview**: 5 features total (5 implemented, 0 in development, 0 design ready, 0 in design, 0 not started)

**Meaning**:
- ⏳ NOT_STARTED
- 📝 IN_DESIGN
- 📘 DESIGN_READY
- 🔄 IN_DEVELOPMENT
- ✅ IMPLEMENTED

---

### 1. [fdd-resource-group-feature-rest-api-foundation](feature-rest-api-foundation/) ✅ HIGH

- **Purpose**: REST API infrastructure with authentication, error handling, and OpenAPI contract
- **Status**: IMPLEMENTED
- **Depends On**: None
- **Blocks**: [feature-type-management](feature-type-management/), [feature-group-management](feature-group-management/), [feature-hierarchy-queries](feature-hierarchy-queries/), [feature-reference-management](feature-reference-management/)
- **Scope**:
  - HTTP server setup with Axum framework
  - Bearer token authentication middleware
  - RFC-9457 Problem Details error formatting
  - OpenAPI specification generation
  - Request validation and response mapping
- **Requirements Covered**:
  - `fdd-resource-group-fr-rest-api`
  - `fdd-resource-group-fr-authorization`
- **Principles Covered**:
  - `fdd-resource-group-principle-stable-contracts`
- **Constraints Affected**:
  - `fdd-resource-group-constraint-api-standards`
  - `fdd-resource-group-constraint-authorization`
- **Phases**:
  - `ph-1`: ✅ IMPLEMENTED — HTTP server and routing setup, request validation
  - `ph-2`: ✅ IMPLEMENTED — Authentication middleware
  - `ph-3`: ✅ IMPLEMENTED — Error handling and RFC-9457 formatting
  - `ph-4`: ✅ IMPLEMENTED — OpenAPI specification

---

### 2. [fdd-resource-group-feature-type-management](feature-type-management/) ✅ HIGH

- **Purpose**: CRUD operations for resource group types with validation and owner-based authorization
- **Status**: IMPLEMENTED
- **Depends On**: [feature-rest-api-foundation](feature-rest-api-foundation/) `ph-2`
- **Blocks**: [feature-group-management](feature-group-management/)
- **Scope**:
  - Create, read, update, delete resource group types
  - Type code format validation (1-63 chars, no spaces, case-insensitive)
  - Owner-based authorization checks
  - Type existence validation for group operations
- **Requirements Covered**:
  - `fdd-resource-group-fr-type-management`
  - `fdd-resource-group-fr-authorization`
- **Principles Covered**:
  - `fdd-resource-group-principle-type-safety`
  - `fdd-resource-group-principle-least-privilege`
- **Constraints Affected**:
  - `fdd-resource-group-constraint-authorization`
- **Phases**:
  - `ph-1`: ✅ IMPLEMENTED — Type CRUD endpoints
  - `ph-2`: ✅ IMPLEMENTED — Type validation and authorization
    - **Depends On**:
      - [feature-rest-api-foundation](feature-rest-api-foundation/) `ph-2`

---

### 3. [fdd-resource-group-feature-group-management](feature-group-management/) ✅ HIGH

- **Purpose**: CRUD operations for resource groups with type validation, hierarchy integrity, and cycle prevention
- **Status**: IMPLEMENTED
- **Depends On**: [feature-rest-api-foundation](feature-rest-api-foundation/) `ph-2`, [feature-type-management](feature-type-management/) `ph-1`
- **Blocks**: [feature-hierarchy-queries](feature-hierarchy-queries/), [feature-reference-management](feature-reference-management/)
- **Scope**:
  - Create, read, update, delete resource groups
  - Parent-child type compatibility validation
  - Hierarchy depth and width constraint enforcement
  - Cycle detection and prevention
  - Subtree move operations
  - Closure Table maintenance for hierarchy operations
- **Requirements Covered**:
  - `fdd-resource-group-fr-entity-management`
  - `fdd-resource-group-fr-cycle-prevention`
  - `fdd-resource-group-fr-hierarchy-constraints`
- **Principles Covered**:
  - `fdd-resource-group-principle-type-safety`
  - `fdd-resource-group-principle-hierarchy-integrity`
  - `fdd-resource-group-principle-domain-isolation`
- **Constraints Affected**:
  - `fdd-resource-group-constraint-hierarchy-limits`
  - `fdd-resource-group-constraint-performance`
  - `fdd-resource-group-constraint-sqlite-storage`
- **Phases**:
  - `ph-1`: ✅ IMPLEMENTED — Group CRUD endpoints
  - `ph-2`: ✅ IMPLEMENTED — Type compatibility validation
    - **Depends On**:
      - [feature-type-management](feature-type-management/) `ph-1`
  - `ph-3`: ✅ IMPLEMENTED — Hierarchy constraints and cycle prevention
  - `ph-4`: ✅ IMPLEMENTED — Closure Table maintenance

---

### 4. [fdd-resource-group-feature-hierarchy-queries](feature-hierarchy-queries/) ✅ HIGH

- **Purpose**: Efficient ancestor and descendant queries using Closure Table pattern
- **Status**: IMPLEMENTED
- **Depends On**: [feature-rest-api-foundation](feature-rest-api-foundation/) `ph-2`, [feature-group-management](feature-group-management/) `ph-4`
- **Blocks**: None
- **Scope**:
  - Ancestor query endpoint with depth constraints
  - Descendant query endpoint with depth and width constraints
  - Closure Table query optimization
  - Result ordering by depth
- **Requirements Covered**:
  - `fdd-resource-group-fr-hierarchy-queries`
  - `fdd-resource-group-fr-hierarchy-constraints`
- **Principles Covered**:
  - `fdd-resource-group-principle-performance-first`
  - `fdd-resource-group-principle-hierarchy-integrity`
- **Constraints Affected**:
  - `fdd-resource-group-constraint-performance`
  - `fdd-resource-group-constraint-scalability`
- **Phases**:
  - `ph-1`: ✅ IMPLEMENTED — Ancestor query endpoint
  - `ph-2`: ✅ IMPLEMENTED — Descendant query endpoint
    - **Depends On**:
      - [feature-group-management](feature-group-management/) `ph-4`
  - `ph-3`: ✅ IMPLEMENTED — Query optimization and constraint application

---

### 5. [fdd-resource-group-feature-reference-management](feature-reference-management/) ✅ MEDIUM

- **Purpose**: External resource reference tracking with deletion protection
- **Status**: IMPLEMENTED
- **Depends On**: [feature-rest-api-foundation](feature-rest-api-foundation/) `ph-2`, [feature-group-management](feature-group-management/) `ph-1`
- **Blocks**: None
- **Scope**:
  - Create external resource references
  - Delete references
  - List references for a group
  - Prevent group deletion when references exist
- **Requirements Covered**:
  - `fdd-resource-group-fr-reference-management`
- **Principles Covered**:
  - `fdd-resource-group-principle-hierarchy-integrity`
- **Phases**:
  - `ph-1`: ✅ IMPLEMENTED — Reference CRUD endpoints
  - `ph-2`: ✅ IMPLEMENTED — Deletion protection logic
    - **Depends On**:
      - [feature-group-management](feature-group-management/) `ph-1`

---

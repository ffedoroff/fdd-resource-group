# Technical Design: resource-group

## A. Architecture Overview

### Architectural Vision

The Resource Group system is designed as a REST API service for managing hierarchical resource group structures with type validation and efficient hierarchy queries. The design prioritizes clean separation between API layer, business logic, and data access, enabling efficient hierarchy operations through Closure Table pattern while maintaining strict type validation and relationship constraints.

We adopt a Layered Architecture approach with clear boundaries between presentation (REST API), application (business logic and validation), and infrastructure (persistence). The system exposes a REST API described by an OpenAPI contract, treating the contract as the authoritative boundary for clients and enabling tooling (client generation, documentation, validation).

The system uses Closure Table pattern for efficient ancestor/descendant queries, ensuring fast hierarchy traversal even for deep hierarchies. Type validation is enforced at the application layer to prevent invalid parent-child relationships, and cycle detection ensures hierarchy integrity.

### Architecture drivers

#### Product requirements

| FDD ID | Solution short description |
|--------|----------------------------|
| `fdd-resource-group-fr-type-management` | REST API endpoints for CRUD operations on types with validation and owner-based authorization |
| `fdd-resource-group-fr-entity-management` | REST API endpoints for CRUD operations on groups with type validation and hierarchy integrity checks |
| `fdd-resource-group-fr-cycle-prevention` | Cycle detection algorithm during hierarchy operations to prevent circular references |
| `fdd-resource-group-fr-hierarchy-queries` | Closure Table pattern for efficient ancestor/descendant queries with depth/width constraints |
| `fdd-resource-group-fr-reference-management` | Reference tracking with deletion protection to prevent orphaned external resource links |
| `fdd-resource-group-fr-authorization` | Bearer token authentication with application-based authorization and type owner checks |
| `fdd-resource-group-fr-rest-api` | OpenAPI-described REST API with RFC-9457 Problem Details error format |
| `fdd-resource-group-fr-hierarchy-constraints` | Configurable max_depth and max_width constraints enforced at service level |

### Architecture Layers

| Layer | Responsibility | Technology |
|-------|---------------|------------|
| Presentation | HTTP REST API, request validation, authentication entry points, response mapping, RFC-9457 error formatting | Rust (Axum), OpenAPI-driven contracts |
| Application | Use-case orchestration, type validation, hierarchy integrity checks, cycle prevention, transactional boundaries | Rust application services |
| Domain | Business entities and rules (resource group types, groups, hierarchy relationships, references) | Rust domain module |
| Infrastructure | Persistence, Closure Table management, migrations, token storage | SQLite, SQLx, on-prem deployment |

## B. Principles & Constraints

### B.1: Design Principles

#### Stable Contracts First

**ID**: `fdd-resource-group-principle-stable-contracts`

<!-- fdd-id-content -->
The OpenAPI specification is the authoritative contract for external integrations. Changes to API surface must be versioned and reviewed to avoid breaking clients.
<!-- fdd-id-content -->

#### Type Safety and Validation

**ID**: `fdd-resource-group-principle-type-safety`

<!-- fdd-id-content -->
Type validation must be enforced at the application boundary for all hierarchy operations. Invalid parent-child relationships must be rejected before persistence. Type code format validation ensures consistency across the system.
<!-- fdd-id-content -->

#### Hierarchy Integrity

**ID**: `fdd-resource-group-principle-hierarchy-integrity`

<!-- fdd-id-content -->
The system must guarantee hierarchy integrity through cycle detection, constraint validation (max_depth, max_width), and transactional operations. Closure Table pattern ensures efficient queries while maintaining referential integrity.
<!-- fdd-id-content -->

#### Domain Logic Isolated

**ID**: `fdd-resource-group-principle-domain-isolation`

<!-- fdd-id-content -->
Business rules and invariants must live in the domain/application core and must not depend on HTTP frameworks or database libraries. Adapters translate external representations to domain concepts.
<!-- fdd-id-content -->

#### Least Privilege by Default

**ID**: `fdd-resource-group-principle-least-privilege`

<!-- fdd-id-content -->
Authorization is enforced at the application boundary for every operation. Application-based authentication ensures only authenticated applications can modify resource groups. Type owners can only modify their own types.
<!-- fdd-id-content -->

#### Performance First

**ID**: `fdd-resource-group-principle-performance-first`

<!-- fdd-id-content -->
Closure Table pattern is used to optimize hierarchy queries. Write operations must meet ≤500ms (p95) latency targets, and hierarchy queries must execute in ≤200ms (p95) for typical hierarchies.
<!-- fdd-id-content -->

### B.2: Constraints

#### Performance Constraints

**ID**: `fdd-resource-group-constraint-performance`

<!-- fdd-id-content -->
Resource group create and update operations must complete in ≤500ms (p95). Ancestor and descendant queries must execute in ≤200ms (p95) for hierarchies with depth ≤10 and width less than 1000.
<!-- fdd-id-content -->

#### Scalability Constraints

**ID**: `fdd-resource-group-constraint-scalability`

<!-- fdd-id-content -->
The system must support ≥1000 group types and ≥100K resource groups simultaneously. Closure Table pattern must scale efficiently with hierarchy depth and width.
<!-- fdd-id-content -->

#### Hierarchy Constraints

**ID**: `fdd-resource-group-constraint-hierarchy-limits`

<!-- fdd-id-content -->
Maximum hierarchy depth is 10 (configurable, maximum 10). Maximum width is optional and configurable. Write operations that violate constraints must be rejected. Existing data must not be deleted when constraints change.
<!-- fdd-id-content -->

#### API Standards Compliance

**ID**: `fdd-resource-group-constraint-api-standards`

<!-- fdd-id-content -->
REST API must follow HyperSpot REST API standards. All errors must be returned in RFC-9457 Problem Details format. API must use standard HTTP status codes and headers (Location for created resources).
<!-- fdd-id-content -->

#### Authorization Requirement

**ID**: `fdd-resource-group-constraint-authorization`

<!-- fdd-id-content -->
All REST API endpoints must require authentication via Bearer token. Application-based authorization is mandatory for all modification operations. Type owners can only modify their own types.
<!-- fdd-id-content -->

#### SQLite as Primary Database

**ID**: `fdd-resource-group-constraint-sqlite-storage`

<!-- fdd-id-content -->
SQLite is the primary persistence technology. Data access patterns must consider SQLite limitations (single-writer, file-based storage) and apply appropriate concurrency and transaction strategies. Closure Table operations must be optimized for SQLite.
<!-- fdd-id-content -->

#### Rust Implementation

**ID**: `fdd-resource-group-constraint-rust-implementation`

<!-- fdd-id-content -->
The implementation language is Rust. System design must align with Rust's strengths (memory safety, explicit concurrency) and ecosystem choices (Axum, SQLx, Tokio).
<!-- fdd-id-content -->

## C. Technical Architecture

### C.1: Domain Model

**Technology**: JSON Schema
**Location**: [schemas/](../../schemas/) ([README](../../schemas/README.md))

**Core Entities**:
- ResourceGroupType - Type definition with code, allowed parent types, and owner information
- ResourceGroup - Group entity with ID, type, name, external identifier, and parent reference
- ResourceGroupReference - Reference to external resource linked to a group
- ClosureTable - Ancestor-descendant relationships for efficient hierarchy queries

**Relationships**:
- ResourceGroupType → ResourceGroupType: allowed parent types define valid hierarchy relationships
- ResourceGroup → ResourceGroup: parent-child relationships form the hierarchy
- ResourceGroup → ResourceGroupReference: groups may have multiple external resource references
- ClosureTable → ResourceGroup: stores all ancestor-descendant paths for efficient queries

**Core Invariants**:
- Type code must be 1-63 characters, no spaces, case-insensitive unique
- Parent-child relationships must comply with type definitions
- No cycles allowed in hierarchy
- Groups with active references cannot be deleted
- Hierarchy depth must not exceed max_depth constraint
- Hierarchy width must not exceed max_width constraint (if configured)

### C.2: Component Model

```mermaid
graph TD
  External[External Application] -->|HTTP REST| Api[HTTP API Adapter]
  Api -->|Commands/Queries| App[Application Services]
  App --> TypeMgr[Type Management Service]
  App --> GroupMgr[Group Management Service]
  App --> HierarchyQuery[Hierarchy Query Service]
  App --> RefMgr[Reference Management Service]
  App --> Auth[Authorization Service]
  TypeMgr --> Domain[Domain Model]
  GroupMgr --> Domain
  HierarchyQuery --> Domain
  RefMgr --> Domain
  App --> Repo[Persistence Port]
  Repo --> Sqlite[SQLite Adapter]
  Auth --> TokenStore[Token Storage]
```

**Components**:
- **HTTP API Adapter**: Exposes REST endpoints, validates requests, maps to application commands/queries, formats RFC-9457 error responses
- **Application Services**: Orchestrates use cases, enforces transactional boundaries, applies authorization
- **Type Management Service**: Manages resource group types, validates type code format, enforces owner-based authorization
- **Group Management Service**: Manages resource groups, validates type compatibility, enforces hierarchy constraints, prevents cycles
- **Hierarchy Query Service**: Provides efficient ancestor/descendant queries using Closure Table, applies depth/width constraints
- **Reference Management Service**: Manages external resource references, enforces deletion protection
- **Authorization Service**: Token verification, application authentication, type owner checks
- **Domain Model**: Resource group type, group, reference, and hierarchy concepts and invariants
- **SQLite Adapter**: Implements persistence ports using SQLite, manages Closure Table
- **Token Storage**: Stores and validates bearer tokens for application authentication

**Interactions**:
- HTTP API Adapter → Application Services: translates API calls into use-case invocations
- Application Services → Domain Model: validates invariants and performs state changes
- Application Services → SQLite Adapter: persists and queries domain state, maintains Closure Table
- Authorization Service → Token Storage: verifies bearer tokens and extracts application identity

### C.3: API Contracts

**Technology**: REST/OpenAPI
**Location**: [api/openapi.yaml](../../api/openapi.yaml)

**Endpoints Overview**:
- `POST /types` - Create resource group type
- `GET /types/{type_code}` - Get resource group type
- `PATCH /types/{type_code}` - Update resource group type
- `DELETE /types/{type_code}` - Delete resource group type
- `GET /types` - List resource group types
- `POST /groups` - Create resource group
- `GET /groups/{group_id}` - Get resource group
- `PATCH /groups/{group_id}` - Update resource group
- `DELETE /groups/{group_id}` - Delete resource group
- `POST /groups/{group_id}/move` - Move subtree to new parent
- `GET /groups/{group_id}/ancestors` - Get all ancestors
- `GET /groups/{group_id}/descendants` - Get all descendants
- `POST /groups/{group_id}/references` - Create external resource reference
- `DELETE /groups/{group_id}/references/{reference_id}` - Delete reference
- `GET /groups/{group_id}/references` - List references

**Error Handling**:
- All errors returned in RFC-9457 Problem Details format
- Use consistent error shape (type, title, status, detail, instance) for client-visible errors
- Prefer 4xx for validation/authz errors, 5xx for unexpected failures

**AuthN/AuthZ Entry Points**:
- Clients obtain a bearer token via external authentication service
- All protected endpoints require bearer token authentication
- Authorization checks verify application identity and type ownership

**Versioning Strategy**:
- API version is tracked in the OpenAPI `info.version` field
- Backwards-compatible changes preferred
- Breaking changes require version increment

### C.4: Interactions & Sequences

#### Sequence: Create Resource Group with Type Validation

**Use Case**: `fdd-resource-group-usecase-create-hierarchy`

**Actor**: `fdd-resource-group-actor-application-service`

```mermaid
sequenceDiagram
    participant App as Application Service
    participant API as HTTP API Adapter
    participant Auth as Authorization Service
    participant GroupMgr as Group Management Service
    participant TypeMgr as Type Management Service
    participant Domain as Domain Model
    participant DB as SQLite Adapter

    App->>API: POST /groups {type, name, parent_id}
    API->>Auth: Verify bearer token
    Auth-->>API: Application identity
    API->>GroupMgr: Create group command
    GroupMgr->>TypeMgr: Validate type exists
    TypeMgr-->>GroupMgr: Type definition
    GroupMgr->>Domain: Validate parent-child type compatibility
    Domain-->>GroupMgr: Validation result
    GroupMgr->>Domain: Check hierarchy constraints (depth/width)
    Domain-->>GroupMgr: Constraints valid
    GroupMgr->>DB: Begin transaction
    GroupMgr->>DB: Insert group
    GroupMgr->>DB: Update Closure Table
    GroupMgr->>DB: Commit transaction
    DB-->>GroupMgr: Group created
    GroupMgr-->>API: Group entity
    API-->>App: 201 Created + Location header
```

#### Sequence: Query Ancestors with Closure Table

**Use Case**: `fdd-resource-group-usecase-query-hierarchy`

**Actor**: `fdd-resource-group-actor-application-service`

```mermaid
sequenceDiagram
    participant App as Application Service
    participant API as HTTP API Adapter
    participant Auth as Authorization Service
    participant HierarchyQuery as Hierarchy Query Service
    participant DB as SQLite Adapter

    App->>API: GET /groups/{group_id}/ancestors?max_depth=5
    API->>Auth: Verify bearer token
    Auth-->>API: Application identity
    API->>HierarchyQuery: Query ancestors command
    HierarchyQuery->>DB: SELECT ancestors FROM closure_table WHERE descendant_id = ? AND depth <= ?
    DB-->>HierarchyQuery: Ancestor groups ordered by depth
    HierarchyQuery-->>API: Ancestor list
    API-->>App: 200 OK + JSON array
```

#### Sequence: Move Subtree with Cycle Detection

**Use Case**: `fdd-resource-group-usecase-create-hierarchy`

**Actor**: `fdd-resource-group-actor-application-service`

```mermaid
sequenceDiagram
    participant App as Application Service
    participant API as HTTP API Adapter
    participant Auth as Authorization Service
    participant GroupMgr as Group Management Service
    participant Domain as Domain Model
    participant DB as SQLite Adapter

    App->>API: POST /groups/{group_id}/move {new_parent_id}
    API->>Auth: Verify bearer token
    Auth-->>API: Application identity
    API->>GroupMgr: Move subtree command
    GroupMgr->>Domain: Check if new_parent is descendant
    Domain->>DB: Query closure_table for descendants
    DB-->>Domain: Descendant list
    Domain-->>GroupMgr: Cycle detected (if new_parent in descendants)
    alt Cycle detected
        GroupMgr-->>API: Error: cycle prevention
        API-->>App: 400 Bad Request + RFC-9457
    else No cycle
        GroupMgr->>Domain: Validate type compatibility
        Domain-->>GroupMgr: Types compatible
        GroupMgr->>DB: Begin transaction
        GroupMgr->>DB: Update parent_id
        GroupMgr->>DB: Rebuild Closure Table subtree
        GroupMgr->>DB: Commit transaction
        DB-->>GroupMgr: Subtree moved
        GroupMgr-->>API: Success
        API-->>App: 200 OK
    end
```

### C.5: Database schemas & tables

#### Table resource_group_types

**ID**: `fdd-resource-group-db-table-resource-group-types`

<!-- fdd-id-content -->
**Schema**

| Column | Type | Description |
|--------|------|-------------|
| code | TEXT PRIMARY KEY | Type code (1-63 chars, no spaces, case-insensitive) |
| allowed_parent_types | TEXT | JSON array of allowed parent type codes |
| owner_id | TEXT NOT NULL | Owner identifier |
| owner_type | TEXT NOT NULL | Owner type (e.g., "application") |
| created_at | TIMESTAMP NOT NULL | Creation timestamp |
| updated_at | TIMESTAMP NOT NULL | Last update timestamp |

**PK**: code

**Constraints**:
- code UNIQUE (case-insensitive)
- code length between 1 and 63 characters
- code contains no spaces

**Additional info**: Type code is case-insensitive for uniqueness checks but stored as provided.

**Example**

| code | allowed_parent_types | owner_id | owner_type |
|------|---------------------|----------|------------|
| department | ["organization"] | app-123 | application |
| team | ["department", "organization"] | app-123 | application |
<!-- fdd-id-content -->

#### Table resource_groups

**ID**: `fdd-resource-group-db-table-resource-groups`

<!-- fdd-id-content -->
**Schema**

| Column | Type | Description |
|--------|------|-------------|
| id | TEXT PRIMARY KEY | Unique group identifier (UUID) |
| type_code | TEXT NOT NULL | Foreign key to resource_group_types.code |
| name | TEXT NOT NULL | Group name |
| external_id | TEXT | Optional external identifier |
| parent_id | TEXT | Foreign key to resource_groups.id (NULL for root) |
| created_at | TIMESTAMP NOT NULL | Creation timestamp |
| updated_at | TIMESTAMP NOT NULL | Last update timestamp |

**PK**: id

**Constraints**:
- type_code REFERENCES resource_group_types(code)
- parent_id REFERENCES resource_groups(id) OR NULL
- name NOT NULL

**Additional info**: Parent_id is NULL for root groups. Type validation ensures parent_id compatibility with type_code.

**Example**

| id | type_code | name | external_id | parent_id |
|----|-----------|------|-------------|-----------|
| uuid-1 | organization | Acme Corp | ext-123 | NULL |
| uuid-2 | department | Engineering | ext-456 | uuid-1 |
<!-- fdd-id-content -->

#### Table closure_table

**ID**: `fdd-resource-group-db-table-closure-table`

<!-- fdd-id-content -->
**Schema**

| Column | Type | Description |
|--------|------|-------------|
| ancestor_id | TEXT NOT NULL | Foreign key to resource_groups.id |
| descendant_id | TEXT NOT NULL | Foreign key to resource_groups.id |
| depth | INTEGER NOT NULL | Distance from ancestor to descendant (0 = self) |

**PK**: (ancestor_id, descendant_id)

**Constraints**:
- ancestor_id REFERENCES resource_groups(id)
- descendant_id REFERENCES resource_groups(id)
- depth >= 0
- UNIQUE(ancestor_id, descendant_id)

**Additional info**: Stores all ancestor-descendant paths. Self-references (depth=0) included for query simplicity. Depth=1 represents direct parent-child relationships.

**Example**

| ancestor_id | descendant_id | depth |
|-------------|---------------|------|
| uuid-1 | uuid-1 | 0 |
| uuid-1 | uuid-2 | 1 |
| uuid-1 | uuid-3 | 2 |
| uuid-2 | uuid-2 | 0 |
| uuid-2 | uuid-3 | 1 |
<!-- fdd-id-content -->

#### Table resource_group_references

**ID**: `fdd-resource-group-db-table-resource-group-references`

<!-- fdd-id-content -->
**Schema**

| Column | Type | Description |
|--------|------|-------------|
| id | TEXT PRIMARY KEY | Unique reference identifier (UUID) |
| group_id | TEXT NOT NULL | Foreign key to resource_groups.id |
| external_resource_id | TEXT NOT NULL | External resource identifier |
| external_resource_type | TEXT NOT NULL | External resource type |
| created_at | TIMESTAMP NOT NULL | Creation timestamp |

**PK**: id

**Constraints**:
- group_id REFERENCES resource_groups(id)
- external_resource_id NOT NULL
- external_resource_type NOT NULL
- UNIQUE(group_id, external_resource_id, external_resource_type)

**Additional info**: Prevents deletion of groups with active references. Multiple references per group allowed.

**Example**

| id | group_id | external_resource_id | external_resource_type |
|----|----------|---------------------|----------------------|
| ref-1 | uuid-2 | vm-123 | virtual_machine |
| ref-2 | uuid-2 | vm-456 | virtual_machine |
<!-- fdd-id-content -->

#### Table access_tokens

**ID**: `fdd-resource-group-db-table-access-tokens`

<!-- fdd-id-content -->
**Schema**

| Column | Type | Description |
|--------|------|-------------|
| token_hash | TEXT PRIMARY KEY | SHA-256 hash of bearer token |
| application_id | TEXT NOT NULL | Application identifier |
| expires_at | TIMESTAMP NOT NULL | Token expiration timestamp |
| revoked_at | TIMESTAMP | Revocation timestamp (NULL if active) |
| created_at | TIMESTAMP NOT NULL | Creation timestamp |

**PK**: token_hash

**Constraints**:
- token_hash UNIQUE
- expires_at > created_at
- revoked_at NULL OR revoked_at >= created_at

**Additional info**: Tokens are hashed before storage. Expired or revoked tokens are rejected during authentication.

**Example**

| token_hash | application_id | expires_at | revoked_at |
|------------|----------------|------------|------------|
| sha256-abc | app-123 | 2026-02-01 00:00:00 | NULL |
| sha256-def | app-456 | 2026-01-15 00:00:00 | 2026-01-10 00:00:00 |
<!-- fdd-id-content -->

### C.6: Topology

**ID**: `fdd-resource-group-topology-on-prem`

<!-- fdd-id-content -->
**Physical View**:
- Single binary deployment (Rust executable)
- SQLite database file on local filesystem
- HTTP server listening on configurable port (default: 8080)
- Static file serving for OpenAPI spec (optional)

**Deployment**:
- On-premises single-server deployment
- Configuration via environment variables
- Database file location configurable
- No external service dependencies

**Scaling**:
- Vertical scaling (single instance)
- SQLite single-writer constraint limits horizontal scaling
- Future: Extract to microservices if scale demands
<!-- fdd-id-content -->

### C.7: Tech stack

**ID**: `fdd-resource-group-tech-rust-axum-sqlite`

<!-- fdd-id-content -->
**Languages**:
- Rust (edition 2021)

**Frameworks / Runtime**:
- Axum 0.7 (HTTP framework)
- Tokio 1.x (async runtime)

**Data / Persistence**:
- SQLite (primary database)
- SQLx 0.7 (SQLite runtime, compile-time query checking)

**Serialization**:
- serde / serde_json (JSON serialization)
- serde_yaml (YAML for configuration)

**Observability**:
- tracing (structured logging)
- tracing-subscriber (log formatting)

**Authentication**:
- SHA-256 (token hashing)
- Bearer token authentication
<!-- fdd-id-content -->

## D. Additional Context

This design intentionally keeps the initial system as a layered monolith to simplify deployment and early development. The Closure Table pattern provides efficient hierarchy queries while maintaining data integrity. If future requirements demand horizontal scaling or independent deployment, components can be extracted behind the existing ports while maintaining the same API contract.

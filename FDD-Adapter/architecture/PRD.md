# PRD

## A. Vision

**Purpose**: System for managing hierarchical resource groups with support for typing, relationships, and efficient hierarchy queries.

The resource-group system provides an API for managing hierarchical resource group structures. It supports group typing, defines allowed parent-child relationships, provides efficient ancestor and descendant queries through Closure Table, and manages references to external resources.

The system solves the problem of organizing resources into multi-level hierarchies with type control and depth/width constraints. It is used for organizational structures, resource categorization, and other hierarchical models.

**Target Users**:
- Application Developers - интеграция через REST API
- System Administrators - настройка типов и ограничений
- Backend Services - программное управление группами

**Key Problems Solved**:
- **Hierarchical Management**: Organizing resources into multi-level structures with type validation
- **Efficient Queries**: Fast ancestor/descendant queries through Closure Table
- **Typing and Validation**: Control of allowed parent-child relationships through types
- **External Resource Links**: Managing references to external resources with deletion protection

**Success Criteria**:
- REST API processes create/update group requests in ≤500ms (p95)
- Ancestor/descendant queries execute in ≤200ms (p95) for hierarchies with depth ≤10 and width less than 1000
- Type validation prevents 100% of invalid relationships
- System supports ≥1000 group types and ≥100K groups simultaneously

**Capabilities**:
- Resource group type management (create, update, delete)
- Resource group management (CRUD operations)
- Hierarchical operations (ancestor/descendant queries, subtree moves)
- External resource reference management
- Application-based authorization
- REST API for all operations

## B. Actors

### Human Actors

<!-- No human actors in this system -->

### System Actors

#### Application Service

**ID**: `fdd-resource-group-actor-application-service`

<!-- fdd-id-content -->
**Role**: External applications and services that call the REST API to create, update, and query resource groups.
<!-- fdd-id-content -->

#### Resource Group Service

**ID**: `fdd-resource-group-actor-resource-group-service`

<!-- fdd-id-content -->
**Role**: Core service that processes requests, validates types, manages hierarchy through Closure Table, and provides authorization.
<!-- fdd-id-content -->

## C. Functional Requirements

#### Resource Group Type Management

**ID**: `fdd-resource-group-fr-type-management`

<!-- fdd-id-content -->
The system must provide an API for managing resource group types that define the schema and allowed parent-child relationships. Types include a code (unique identifier), list of allowed parent types, and owner (ID and type). The system must support creating, retrieving, updating, and deleting types with validation.

**Actors**: `fdd-resource-group-actor-application-service`
<!-- fdd-id-content -->

#### Resource Group Entity Management

**ID**: `fdd-resource-group-fr-entity-management`

<!-- fdd-id-content -->
The system must provide an API for managing resource groups organized into hierarchical structures. Groups include ID, type, name, external identifier (optional), and parent group. The system must support creating, retrieving, updating, moving subtrees, and deleting groups with validation of parent and child type compatibility.

**Actors**: `fdd-resource-group-actor-application-service`
<!-- fdd-id-content -->

#### Cycle Prevention

**ID**: `fdd-resource-group-fr-cycle-prevention`

<!-- fdd-id-content -->
The system must prevent creation of cyclic references in the hierarchy. When moving a group, the system must reject operations that make a descendant the parent of its ancestor, creating a cycle in the hierarchy.

**Actors**: `fdd-resource-group-actor-resource-group-service`
<!-- fdd-id-content -->

#### Hierarchy Query Operations

**ID**: `fdd-resource-group-fr-hierarchy-queries`

<!-- fdd-id-content -->
The system must provide efficient hierarchy queries to retrieve all ancestors or descendants of a group. Queries must apply configurable depth (max_depth) and width (max_width) constraints and return results ordered by depth.

**Actors**: `fdd-resource-group-actor-application-service`
<!-- fdd-id-content -->

#### Resource Group References

**ID**: `fdd-resource-group-fr-reference-management`

<!-- fdd-id-content -->
The system must provide functionality for linking resource groups to external resources. The system must support creating and deleting references, as well as prevent deletion of groups with active references.

**Actors**: `fdd-resource-group-actor-application-service`
<!-- fdd-id-content -->

#### Authorization and Access Control

**ID**: `fdd-resource-group-fr-authorization`

<!-- fdd-id-content -->
The system must provide application-based authorization for all operations. Only authenticated applications can modify resource groups. Type owners can modify their types.

**Actors**: `fdd-resource-group-actor-resource-group-service`
<!-- fdd-id-content -->

#### REST API Endpoints

**ID**: `fdd-resource-group-fr-rest-api`

<!-- fdd-id-content -->
The system must provide REST API endpoints for all operations with group types, resource groups, and references. All endpoints must require authentication (Bearer token) and return RFC-9457 Problem Details for errors.

**Actors**: `fdd-resource-group-actor-application-service`
<!-- fdd-id-content -->

#### Hierarchy Constraints Configuration

**ID**: `fdd-resource-group-fr-hierarchy-constraints`

<!-- fdd-id-content -->
The system must support configuration of hierarchy constraints (max_depth, max_width) at the service level. These constraints must be applied to all hierarchy query operations. The system must reject create/move operations that violate the configured constraints.

**Actors**: `fdd-resource-group-actor-resource-group-service`
<!-- fdd-id-content -->

## D. Use Cases

#### UC-001: Create Resource Group Types

**ID**: `fdd-resource-group-usecase-create-types`

<!-- fdd-id-content -->
**Actor**: `fdd-resource-group-actor-application-service`

**Preconditions**:
- Application is authenticated
- Type owner is defined (ID and owner type)

**Flow**:
1. Application creates a resource group type with code and list of allowed parent types through `fdd-resource-group-fr-type-management`
2. System validates type code format (1-63 characters, no spaces, case-insensitive) through `fdd-resource-group-fr-type-management`
3. System sets type owner based on authenticated application through `fdd-resource-group-fr-authorization`
4. Application updates type if needed (changing allowed parent types) through `fdd-resource-group-fr-type-management`
5. Application deletes type only if there are no groups of this type through `fdd-resource-group-fr-type-management`

**Postconditions**:
- Resource group types are created and available for use
- Type owner is set
- Types can be used to create resource groups
<!-- fdd-id-content -->

#### UC-002: Create and Organize Resource Group Hierarchy

**ID**: `fdd-resource-group-usecase-create-hierarchy`

<!-- fdd-id-content -->
**Actor**: `fdd-resource-group-actor-application-service`

**Preconditions**: 
- Application is authenticated
- Resource group types are created and configured
- Type owner is defined

**Flow**:
1. Application creates a root resource group through `fdd-resource-group-fr-entity-management`
2. Application creates child groups with type validation through `fdd-resource-group-fr-entity-management`
3. Application queries hierarchy through `fdd-resource-group-fr-hierarchy-queries` to verify structure
4. Application moves subtree if needed through `fdd-resource-group-fr-entity-management` with cycle checking through `fdd-resource-group-fr-cycle-prevention`

**Postconditions**: 
- Resource group hierarchy is created and available for queries
- All relationships are valid according to types
- No cycles exist
<!-- fdd-id-content -->

#### UC-003: Link External Resources to Resource Groups

**ID**: `fdd-resource-group-usecase-link-resources`

<!-- fdd-id-content -->
**Actor**: `fdd-resource-group-actor-application-service`

**Preconditions**:
- Resource group exists
- Application is authenticated

**Flow**:
1. Application creates a reference to an external resource through `fdd-resource-group-fr-reference-management`
2. Application verifies that group cannot be deleted while there are active references through `fdd-resource-group-fr-reference-management`
3. Application deletes reference when the relationship is no longer needed through `fdd-resource-group-fr-reference-management`

**Postconditions**:
- External resources are linked to resource groups
- Groups with active references are protected from deletion
<!-- fdd-id-content -->

#### UC-004: Query Resource Group Ancestors and Descendants

**ID**: `fdd-resource-group-usecase-query-hierarchy`

<!-- fdd-id-content -->
**Actor**: `fdd-resource-group-actor-application-service`

**Preconditions**:
- Resource group exists in hierarchy
- Hierarchy constraints are configured through `fdd-resource-group-fr-hierarchy-constraints`

**Flow**:
1. Application queries all ancestors of the group through `fdd-resource-group-fr-hierarchy-queries`
2. System applies max_depth and max_width constraints through `fdd-resource-group-fr-hierarchy-constraints`
3. Application queries all descendants of the group through `fdd-resource-group-fr-hierarchy-queries`
4. System returns results ordered by depth

**Postconditions**:
- Application received complete information about ancestors and descendants of the group
- Results comply with configured constraints
<!-- fdd-id-content -->

## E. Non-functional requirements

#### Performance Requirements

**ID**: `fdd-resource-group-nfr-performance`

<!-- fdd-id-content -->
The system must process resource group create and update operations in ≤500ms (p95). Ancestor and descendant queries must execute in ≤200ms (p95) for hierarchies with depth ≤10 and width less than 1000. The system must support ≥1000 group types and ≥100K resource groups simultaneously.
<!-- fdd-id-content -->

#### Security and Authorization

**ID**: `fdd-resource-group-nfr-security`

<!-- fdd-id-content -->
The system must provide application-based authorization for all modification operations. All REST API endpoints must require authentication via Bearer token. Only type owners can modify their types.
<!-- fdd-id-content -->

#### Data Integrity and Validation

**ID**: `fdd-resource-group-nfr-data-integrity`

<!-- fdd-id-content -->
The system must validate all input data: type code format (1-63 characters, no spaces), type compatibility when creating parent-child relationships, prevention of cyclic references, compliance of operations with configured hierarchy constraints (max_depth, max_width). The system must reject operations that violate these rules.
<!-- fdd-id-content -->

#### API Standards Compliance

**ID**: `fdd-resource-group-nfr-api-standards`

<!-- fdd-id-content -->
REST API must follow HyperSpot REST API standards. All errors must be returned in RFC-9457 Problem Details format. API must use standard HTTP status codes and headers (Location for created resources).
<!-- fdd-id-content -->

#### Scalability and Constraints

**ID**: `fdd-resource-group-nfr-scalability`

<!-- fdd-id-content -->
The system must support configurable hierarchy constraints (max_depth default 10, maximum 10; max_width optional). When changing constraints, the system must not delete or overwrite existing data in the database. Write operations that violate new constraints must be rejected until data migration is performed.
<!-- fdd-id-content -->

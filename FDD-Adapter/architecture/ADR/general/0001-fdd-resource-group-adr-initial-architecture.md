# ADR-0001: Initial Resource Group Architecture

**Date**: 2026-01-27

**Status**: Proposed

**ADR ID**: `fdd-resource-group-adr-initial-architecture`

## Context and Problem Statement

The resource-group system needs to manage hierarchical resource group structures with type validation and efficient hierarchy queries. The system must support creating, updating, and querying resource groups organized in multi-level hierarchies with strict type control and relationship constraints. Key challenges include efficient ancestor/descendant queries for deep hierarchies, preventing cyclic references, and maintaining data integrity while meeting performance requirements (≤500ms for writes, ≤200ms for queries).

## Decision Drivers

* Performance requirements: hierarchy queries must execute in ≤200ms (p95) for hierarchies with depth ≤10
* Scalability requirements: system must support ≥1000 group types and ≥100K groups simultaneously
* On-premises deployment constraint: system must be deployable without managed cloud services
* Type safety requirement: strict validation of parent-child relationships based on type definitions
* Data integrity requirement: prevention of cycles and maintenance of referential integrity

## Considered Options

* **Option 1: Layered Architecture with Closure Table (Rust/Axum/SQLite)**
  - Layered architecture with clear separation of concerns
  - Closure Table pattern for efficient hierarchy queries
  - Rust with Axum framework for HTTP API
  - SQLite for persistence with SQLx

* **Option 2: Microservices Architecture with PostgreSQL**
  - Separate services for types, groups, hierarchy queries
  - PostgreSQL with recursive CTEs for hierarchy queries
  - Multiple services communicating via REST/gRPC

* **Option 3: Event-Driven Architecture with Graph Database**
  - Event sourcing for group changes
  - Neo4j or similar graph database for native hierarchy support
  - Event-driven communication between components

## Decision Outcome

Chosen option: **"Option 1: Layered Architecture with Closure Table (Rust/Axum/SQLite)"**, because it provides the best balance of performance, simplicity, and operational requirements for an on-premises deployment.

### Rationale

The Layered Architecture approach provides clear separation between API, business logic, and data access layers, making the system easier to understand and maintain. Closure Table pattern offers O(1) query performance for ancestor/descendant lookups regardless of hierarchy depth, meeting the ≤200ms query requirement. Rust provides memory safety and performance characteristics suitable for high-throughput API operations, while SQLite offers simplicity for on-premises deployment without external database dependencies. The combination of Axum and SQLx provides a modern, type-safe development experience with compile-time query checking.

### Consequences

**Positive Consequences**:
* Closure Table enables efficient hierarchy queries without recursive queries or multiple round trips
* Layered architecture provides clear boundaries and testability
* Rust's memory safety reduces runtime errors and security vulnerabilities
* SQLite simplifies deployment and operations (single file, no external dependencies)
* Type-safe development with SQLx compile-time query checking reduces runtime errors
* On-premises deployment is straightforward with minimal operational overhead

**Negative Consequences**:
* SQLite single-writer constraint limits horizontal scaling (mitigated by vertical scaling for expected load)
* Closure Table requires maintaining additional table with O(n²) worst-case space complexity for deep, wide hierarchies (acceptable for expected max_depth=10, max_width<1000)
* Rust learning curve for teams unfamiliar with the language (mitigated by strong type system and tooling)
* SQLite file-based storage requires careful backup strategy (standard file backup procedures apply)

## Related Design Elements

**Actors**:
* `fdd-resource-group-actor-application-service` - External applications that call the REST API
* `fdd-resource-group-actor-resource-group-service` - Core service that processes requests and manages hierarchy

**Capabilities**:
* Resource group type management with validation
* Resource group CRUD operations with type validation
* Efficient hierarchy queries (ancestors/descendants)
* External resource reference management
* Application-based authorization

**Requirements**:
* `fdd-resource-group-fr-hierarchy-queries` - Efficient hierarchy queries requirement addressed by Closure Table pattern
* `fdd-resource-group-fr-entity-management` - Group management requirement addressed by layered architecture
* `fdd-resource-group-fr-cycle-prevention` - Cycle prevention requirement addressed by application layer validation
* `fdd-resource-group-fr-authorization` - Authorization requirement addressed by Bearer token authentication

**Principles**:
* `fdd-resource-group-principle-performance-first` - Closure Table optimizes hierarchy queries
* `fdd-resource-group-principle-domain-isolation` - Layered architecture isolates domain logic
* `fdd-resource-group-principle-hierarchy-integrity` - Closure Table maintains referential integrity
* `fdd-resource-group-constraint-sqlite-storage` - SQLite chosen for on-premises deployment
* `fdd-resource-group-constraint-rust-implementation` - Rust chosen for implementation language

# Patterns

**Version**: 1.0  
**Last Updated**: 2026-01-27  
**Purpose**: Define architectural patterns used in resource-group system

---

## Layered Architecture

### Pattern Description

**Three-layer architecture** with clear separation of concerns:

1. **Presentation Layer** (HTTP REST API)
   - Request validation
   - Authentication entry points
   - Response mapping
   - RFC-9457 error formatting

2. **Application Layer** (Business Logic)
   - Use-case orchestration
   - Type validation
   - Hierarchy integrity checks
   - Cycle prevention
   - Transactional boundaries

3. **Infrastructure Layer** (Persistence)
   - SQLite persistence
   - Closure Table management
   - Database migrations
   - Token storage

### Benefits

- Clear boundaries between layers
- Testability (mock infrastructure layer)
- Domain logic isolated from HTTP/database concerns
- Easy to understand and maintain

### Implementation

**Components**:
- HTTP API Adapter (Axum handlers)
- Application Services (use-case orchestration)
- Domain Model (business entities and rules)
- SQLite Adapter (persistence implementation)

---

## Closure Table Pattern

### Pattern Description

**Closure Table** stores all ancestor-descendant relationships in a separate table for efficient hierarchy queries.

**Table Structure**:
- `ancestor_id` - Reference to ancestor group
- `descendant_id` - Reference to descendant group
- `depth` - Distance from ancestor to descendant

### Benefits

- O(1) query performance for ancestor/descendant lookups
- Efficient queries regardless of hierarchy depth
- Meets ≤200ms (p95) query requirement

### Implementation

**Queries**:
```sql
-- Get all ancestors
SELECT ancestor_id FROM closure_table 
WHERE descendant_id = ? AND depth <= ?

-- Get all descendants
SELECT descendant_id FROM closure_table 
WHERE ancestor_id = ? AND depth <= ?
```

**Maintenance**:
- Insert closure paths when creating groups
- Rebuild subtree when moving groups
- Delete paths when deleting groups

### Trade-offs

- Additional storage (O(n²) worst-case for deep, wide hierarchies)
- Write operations require maintaining closure table
- Acceptable for expected max_depth=10, max_width<1000

---

## Domain Logic Isolation

### Pattern Description

**Domain logic** lives in domain/application core and does not depend on HTTP frameworks or database libraries.

**Boundaries**:
- Domain entities are framework-agnostic
- Business rules enforced at application layer
- Adapters translate external representations to domain concepts

### Benefits

- Domain logic testable without HTTP/database
- Framework changes don't affect business logic
- Clear separation of concerns

### Implementation

**Domain Module**:
- ResourceGroupType entity
- ResourceGroup entity
- ResourceGroupReference entity
- Business rules and invariants

**Adapters**:
- HTTP API Adapter (translates HTTP requests to domain commands)
- SQLite Adapter (translates domain entities to database rows)

---

## Transactional Boundaries

### Pattern Description

**Transactions** ensure atomicity for hierarchy operations (group creation, moves, deletions).

**Scope**:
- Group creation + Closure Table updates
- Group moves + Closure Table rebuilds
- Group deletions + Closure Table cleanup

### Implementation

**SQLite Transactions**:
- Begin transaction before multi-step operations
- Commit on success
- Rollback on failure

**Application Layer**:
- Transaction boundaries defined in application services
- Infrastructure layer implements transaction management

---

## Type Validation Pattern

### Pattern Description

**Type validation** enforced at application boundary before persistence.

**Validation Rules**:
1. Type code format (1-63 chars, no spaces)
2. Parent-child type compatibility (check `allowed_parent_types`)
3. Hierarchy constraints (max_depth, max_width)
4. Cycle detection

### Implementation

**Application Services**:
- Validate type exists before group operations
- Check parent-child type compatibility
- Enforce hierarchy constraints
- Detect cycles before allowing moves

---

## Authorization Pattern

### Pattern Description

**Application-based authorization** with type owner checks.

**Authorization Levels**:
1. **Application Authentication**: Verify bearer token, extract application identity
2. **Type Owner Authorization**: Type owners can only modify their own types

### Implementation

**Authorization Service**:
- Token verification (extract application identity)
- Type owner checks (compare owner_id/owner_type from token)
- Authorization middleware (Axum)

---

## Source

**Discovered from**:
- `architecture/DESIGN.md` - Section A (Architecture Overview), Section C.2 (Component Model)
- `architecture/ADR/general/0001-fdd-resource-group-adr-initial-architecture.md` - Architecture decision
- `fdd-resource-group-principle-domain-isolation` - Domain isolation principle
- `fdd-resource-group-principle-hierarchy-integrity` - Hierarchy integrity principle

---

## Validation Checklist

Agent MUST verify before implementation:
- [ ] Layered architecture boundaries are clear
- [ ] Closure Table is maintained correctly
- [ ] Domain logic has no HTTP/database dependencies
- [ ] Transactions wrap multi-step operations
- [ ] Type validation is enforced at application boundary
- [ ] Authorization checks are in place

**Self-test**:
- [ ] Did I check all criteria?
- [ ] Are patterns correctly implemented?
- [ ] Do patterns match DESIGN.md?

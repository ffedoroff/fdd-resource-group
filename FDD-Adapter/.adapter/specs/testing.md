# Testing

**Version**: 1.0  
**Last Updated**: 2026-01-27  
**Purpose**: Define testing strategy and practices for resource-group project

---

## Test Framework

**Framework**: Rust built-in test framework (`cargo test`)

**Why Built-in**:
- No external dependencies required
- Integrated with Cargo
- Supports async tests with Tokio

**Async Testing**: Use `#[tokio::test]` attribute for async test functions

---

## Test Structure

### Test Location

**Unit Tests**: In same file as code (in `#[cfg(test)]` module)
```rust
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_validate_type_code() {
        // ...
    }
}
```

**Integration Tests**: In `tests/` directory
```
tests/
├── integration_test.rs
├── api_test.rs
└── database_test.rs
```

### Test Organization

**By Layer**:
- `tests/api/` - HTTP API tests
- `tests/application/` - Application service tests
- `tests/infrastructure/` - Database adapter tests

**By Feature**:
- `tests/type_management_test.rs`
- `tests/group_management_test.rs`
- `tests/hierarchy_query_test.rs`

---

## Running Tests

### Run All Tests

```bash
cargo test
```

### Run Specific Test

```bash
cargo test test_create_group
```

### Run Tests with Output

```bash
cargo test -- --nocapture
```

### Run Tests in Parallel

```bash
cargo test -- --test-threads=1  # Sequential
cargo test -- --test-threads=4   # Parallel (default)
```

---

## Test Database

### In-Memory SQLite

**Use**: `:memory:` SQLite database for tests

**Setup**:
```rust
use sqlx::SqlitePool;

#[tokio::test]
async fn test_create_group() {
    let pool = SqlitePool::connect("sqlite::memory:").await.unwrap();
    sqlx::migrate!("./migrations").run(&pool).await.unwrap();
    // Test code
}
```

### Test Fixtures

**Helper Functions**: Create test data helpers
```rust
async fn setup_test_db() -> SqlitePool {
    let pool = SqlitePool::connect("sqlite::memory:").await.unwrap();
    sqlx::migrate!("./migrations").run(&pool).await.unwrap();
    pool
}

async fn create_test_type(pool: &SqlitePool) -> String {
    // Create test type and return code
}
```

---

## Test Types

### Unit Tests

**Scope**: Test individual functions/modules in isolation

**Example**:
```rust
#[test]
fn test_type_code_validation() {
    assert!(validate_type_code("valid-code").is_ok());
    assert!(validate_type_code("").is_err());
    assert!(validate_type_code(&"a".repeat(64)).is_err());
}
```

### Integration Tests

**Scope**: Test component interactions

**Example**:
```rust
#[tokio::test]
async fn test_create_group_with_validation() {
    let pool = setup_test_db().await;
    let service = GroupService::new(pool);
    
    let request = CreateGroupRequest {
        type_code: "test-type".to_string(),
        name: "Test Group".to_string(),
        parent_id: None,
    };
    
    let result = service.create_group(request).await;
    assert!(result.is_ok());
}
```

### API Tests

**Scope**: Test HTTP endpoints end-to-end

**Example**:
```rust
#[tokio::test]
async fn test_post_groups_endpoint() {
    let app = create_test_app().await;
    let response = app
        .post("/groups")
        .json(&json!({
            "type_code": "test-type",
            "name": "Test Group"
        }))
        .send()
        .await;
    
    assert_eq!(response.status(), 201);
}
```

---

## Test Coverage Areas

### Domain Logic

- Type code validation
- Parent-child type compatibility checks
- Hierarchy constraint validation (max_depth, max_width)
- Cycle detection

### Application Services

- Group creation with validation
- Group updates with type checks
- Hierarchy queries (ancestors/descendants)
- Reference management

### Infrastructure

- Database operations (CRUD)
- Closure Table maintenance
- Transaction handling

### API Layer

- Request validation
- Authentication/authorization
- Error response formatting (RFC-9457)
- Response mapping

---

## Mocking

### Database Mocking

**Option 1**: Use in-memory SQLite (preferred for integration tests)

**Option 2**: Mock database adapter trait (for unit tests)
```rust
trait Database {
    async fn get_group(&self, id: &str) -> Result<Option<Group>>;
}

struct MockDatabase {
    // Mock implementation
}
```

### External Services

**Token Store**: Mock token verification for tests
```rust
struct MockTokenStore {
    // Mock implementation
}
```

---

## Test Data

### Test Fixtures

**Helper Functions**: Create reusable test data
```rust
fn create_test_group_request() -> CreateGroupRequest {
    CreateGroupRequest {
        type_code: "test-type".to_string(),
        name: "Test Group".to_string(),
        parent_id: None,
    }
}
```

### Test Database Setup

**Migrations**: Run migrations before tests
```rust
async fn setup_test_db() -> SqlitePool {
    let pool = SqlitePool::connect("sqlite::memory:").await.unwrap();
    sqlx::migrate!("./migrations").run(&pool).await.unwrap();
    pool
}
```

---

## Performance Testing

### Query Performance

**Target**: ≤200ms (p95) for hierarchy queries

**Test Approach**:
- Create test hierarchy (depth 10, width 1000)
- Measure query execution time
- Verify p95 latency meets requirement

### Write Performance

**Target**: ≤500ms (p95) for write operations

**Test Approach**:
- Measure group creation/update time
- Verify p95 latency meets requirement

---

## CI/CD Integration

### Test Command

```bash
cargo test --all-features
```

### Coverage

**Tool**: `cargo-tarpaulin`

**Installation**:
```bash
cargo install cargo-tarpaulin
```

**Command**:
```bash
cargo tarpaulin --out Html --output-dir coverage
```

**Coverage Threshold**:
- **Minimum overall coverage**: 80%
- **Minimum per-file coverage**: 70%
- Coverage reports are generated in `coverage/` directory

**CI Integration**:
- Coverage is measured in CI via `.github/workflows/coverage.yml`
- Coverage reports are uploaded to Codecov
- Coverage threshold enforcement is recommended but not blocking by default

---

## Source

**Discovered from**:
- Rust standard testing practices
- `architecture/DESIGN.md` - Performance requirements
- Common Rust testing patterns

---

## Validation Checklist

Agent MUST verify before implementation:
- [ ] Tests use `#[test]` or `#[tokio::test]` attributes
- [ ] Test database uses in-memory SQLite
- [ ] Migrations run before tests
- [ ] Tests cover domain logic, services, and API
- [ ] Tests can run via `cargo test`
- [ ] Performance tests verify latency requirements
- [ ] Coverage meets threshold (80% overall, 70% per-file)

**Self-test**:
- [ ] Did I check all criteria?
- [ ] Are test examples correct?
- [ ] Do tests match project structure?

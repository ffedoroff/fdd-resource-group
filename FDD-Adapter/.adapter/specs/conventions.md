# Code Conventions

**Version**: 1.0  
**Last Updated**: 2026-01-27  
**Purpose**: Define coding style and conventions for resource-group project

---

## Rust Code Style

### Naming Conventions

**Modules**: `snake_case`
```rust
mod resource_group;
mod type_management;
```

**Functions**: `snake_case`
```rust
fn create_resource_group(group: CreateGroupRequest) -> Result<Group> {
    // ...
}
```

**Structs**: `PascalCase`
```rust
struct ResourceGroup {
    id: String,
    type_code: String,
    name: String,
}

struct CreateGroupRequest {
    type_code: String,
    name: String,
    parent_id: Option<String>,
}
```

**Enums**: `PascalCase` with variants in `PascalCase`
```rust
enum Error {
    ValidationError(String),
    NotFound(String),
    AuthorizationFailed,
}
```

**Constants**: `SCREAMING_SNAKE_CASE`
```rust
const MAX_DEPTH: u32 = 10;
const MAX_TYPE_CODE_LENGTH: usize = 63;
```

**Private items**: No special prefix (Rust visibility system handles this)
```rust
fn validate_type_code(code: &str) -> Result<()> {
    // ...
}
```

### Type System

**Use Rust types**:
- `String` for owned strings
- `&str` for string slices
- `Option<T>` for nullable values
- `Result<T, E>` for fallible operations
- `Vec<T>` for collections

**Example**:
```rust
fn get_group(id: &str) -> Result<Option<ResourceGroup>> {
    // ...
}
```

### Error Handling

**Result Type**: Use `Result<T, E>` for fallible operations

**Error Types**: Define project-specific error types
```rust
#[derive(Debug)]
pub enum ResourceGroupError {
    ValidationError(String),
    NotFound(String),
    AuthorizationFailed,
    DatabaseError(sqlx::Error),
}
```

**Error Propagation**: Use `?` operator
```rust
fn create_group(request: CreateGroupRequest) -> Result<Group> {
    validate_type_code(&request.type_code)?;
    let group = insert_group(&request).await?;
    Ok(group)
}
```

---

## Async/Await Patterns

**Async Functions**: Use `async fn` for I/O operations
```rust
async fn get_group_by_id(id: &str) -> Result<Option<ResourceGroup>> {
    // ...
}
```

**Async Runtime**: Tokio runtime (configured in main)

**Database Operations**: All database operations are async
```rust
async fn insert_group(group: &CreateGroupRequest) -> Result<Group> {
    sqlx::query_as!(Group, "INSERT INTO resource_groups ...")
        .execute(&pool)
        .await?;
    // ...
}
```

---

## File Organization

### Project Structure

```
src/
├── main.rs                 # Application entry point
├── api/                    # HTTP API layer
│   ├── handlers/          # Request handlers
│   ├── middleware/        # Auth, error handling
│   └── routes.rs          # Route definitions
├── application/            # Application services
│   ├── type_service.rs
│   ├── group_service.rs
│   └── hierarchy_service.rs
├── domain/                 # Domain entities
│   ├── resource_group.rs
│   ├── resource_group_type.rs
│   └── reference.rs
├── infrastructure/         # Infrastructure adapters
│   ├── database.rs        # SQLite adapter
│   └── token_store.rs     # Token storage
└── error.rs               # Error types
```

### Module Organization

**Layer separation**: Clear boundaries between layers
- `api/` - HTTP concerns only
- `application/` - Business logic
- `domain/` - Domain entities (no dependencies on api/infrastructure)
- `infrastructure/` - Persistence, external services

---

## Database Conventions

### SQL Naming

**Tables**: `snake_case`
- `resource_group_types`
- `resource_groups`
- `resource_group_references`
- `closure_table`

**Columns**: `snake_case`
- `type_code`
- `parent_id`
- `created_at`

### SQLx Usage

**Compile-time Query Checking**: Use `sqlx::query_as!` when possible
```rust
let group = sqlx::query_as!(
    ResourceGroup,
    "SELECT id, type_code, name FROM resource_groups WHERE id = ?",
    id
)
.fetch_optional(&pool)
.await?;
```

**Migrations**: Use SQLx migrations in `migrations/` directory

---

## API Conventions

### Request/Response Types

**Request Types**: Suffix with `Request`
```rust
struct CreateGroupRequest {
    type_code: String,
    name: String,
    parent_id: Option<String>,
}
```

**Response Types**: Use domain entities or DTOs
```rust
struct GroupResponse {
    id: String,
    type_code: String,
    name: String,
    parent_id: Option<String>,
}
```

### Handler Functions

**Naming**: `{action}_{resource}`
```rust
async fn create_group(State(state): State<AppState>, Json(request): Json<CreateGroupRequest>) -> Result<impl IntoResponse> {
    // ...
}
```

**Error Responses**: Use RFC-9457 Problem Details format

---

## Testing Conventions

### Test Organization

**Test Files**: `{module}_test.rs` or `tests/{module}.rs`

**Test Functions**: `#[tokio::test]` for async tests
```rust
#[tokio::test]
async fn test_create_group() {
    // ...
}
```

**Test Database**: Use in-memory SQLite for tests
```rust
let pool = sqlx::SqlitePool::connect(":memory:").await?;
```

---

## Documentation

### Doc Comments

**Public API**: Use `///` doc comments
```rust
/// Creates a new resource group with type validation.
///
/// # Errors
///
/// Returns `ValidationError` if type code is invalid or parent-child
/// relationship is not allowed.
pub async fn create_group(request: CreateGroupRequest) -> Result<Group> {
    // ...
}
```

### Code Comments

**Complex Logic**: Use `//` comments for non-obvious logic
```rust
// Rebuild closure table for entire subtree after move
rebuild_closure_table(&pool, &subtree_root_id).await?;
```

---

## Source

**Discovered from**:
- Rust standard naming conventions
- `architecture/DESIGN.md` - Layer structure
- Common Rust patterns (async/await, error handling)

---

## Validation Checklist

Agent MUST verify before implementation:
- [ ] Module names use `snake_case`
- [ ] Struct names use `PascalCase`
- [ ] Function names use `snake_case`
- [ ] Constants use `SCREAMING_SNAKE_CASE`
- [ ] Error handling uses `Result<T, E>`
- [ ] Async functions use `async fn`
- [ ] Database operations are async
- [ ] File organization follows layer structure

**Self-test**:
- [ ] Did I check all criteria?
- [ ] Are naming conventions consistent?
- [ ] Do examples match Rust standards?

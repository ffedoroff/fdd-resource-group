# Build & Deploy

**Version**: 1.0  
**Last Updated**: 2026-01-27  
**Purpose**: Define build, deployment, and execution procedures for resource-group

---

## Build Process

**Build Tool**: Cargo (Rust package manager)

**Build Command**:
```bash
cargo build
```

**Release Build**:
```bash
cargo build --release
```

**Output**: Binary executable in `target/release/resource-group` (or `target/debug/resource-group` for debug)

---

## Dependencies

### Runtime Dependencies

**Cargo.toml** dependencies:
- `axum` - HTTP web framework
- `tokio` - Async runtime
- `sqlx` - SQL toolkit with SQLite support
- `serde` - Serialization framework
- `serde_json` - JSON support

### Development Dependencies

- `sqlx-cli` - Database migration tooling
- Testing framework (built into Rust)

---

## Database Migrations

### Migration Tool

**SQLx CLI**: Used for database migrations

**Installation**:
```bash
cargo install sqlx-cli --features sqlite
```

### Migration Commands

**Create Migration**:
```bash
sqlx migrate add {migration_name}
```

**Run Migrations**:
```bash
sqlx migrate run
```

**Revert Migration**:
```bash
sqlx migrate revert
```

### Migration Location

**Directory**: `migrations/`

**Format**: `{timestamp}_{migration_name}.sql`

---

## Execution

### Development Mode

**Run Application**:
```bash
cargo run
```

**With Environment Variables**:
```bash
DATABASE_URL=sqlite:./resource-group.db cargo run
```

### Production Mode

**Build Release Binary**:
```bash
cargo build --release
```

**Run Binary**:
```bash
./target/release/resource-group
```

---

## Configuration

### Environment Variables

**Database URL**:
- `DATABASE_URL` - SQLite database file path (e.g., `sqlite:./resource-group.db`)

**Server Configuration**:
- `RUST_LOG` - Log level (e.g., `info`, `debug`)
- `BIND_ADDRESS` - Server bind address (e.g., `0.0.0.0:8080`)

### Configuration File

**Location**: `config/` (optional, can use environment variables)

---

## Testing

### Run Tests

**All Tests**:
```bash
cargo test
```

**Specific Test**:
```bash
cargo test test_create_group
```

**With Output**:
```bash
cargo test -- --nocapture
```

### Test Database

**In-Memory SQLite**: Tests use `:memory:` SQLite database

**Test Migrations**: Run migrations before tests or use test fixtures

---

## Deployment

### On-Premises Deployment

**Requirements**:
- Rust binary executable
- SQLite database file
- Configuration (environment variables or config file)

**Deployment Steps**:
1. Build release binary: `cargo build --release`
2. Copy binary to deployment location
3. Create database: Run migrations (`sqlx migrate run`)
4. Configure environment variables
5. Run binary

### Docker Deployment (Future)

**Dockerfile** (to be created):
- Multi-stage build (build + runtime)
- SQLite database volume
- Environment variable configuration

---

## Development Workflow

### Setup

```bash
# Install Rust toolchain
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh

# Install SQLx CLI
cargo install sqlx-cli --features sqlite

# Clone repository
git clone <repository-url>
cd resource-group

# Run migrations
sqlx migrate run

# Run application
cargo run
```

### Making Changes

```bash
# 1. Make code changes

# 2. Run tests
cargo test

# 3. Build
cargo build

# 4. Run locally
cargo run

# 5. Commit changes
git add .
git commit -m "Description"
```

---

## Platform Compatibility

**Supported Platforms**:
- ✅ Linux
- ✅ macOS
- ✅ Windows (with Rust toolchain)

**Requirements**:
- Rust stable toolchain
- SQLite (included with SQLx)
- File system access for SQLite database

---

## Source

**Discovered from**:
- `architecture/DESIGN.md` - Technology choices (Rust, SQLite)
- `architecture/ADR/general/0001-fdd-resource-group-adr-initial-architecture.md` - Architecture decision
- Rust/Cargo standard practices

---

## Validation Checklist

Agent MUST verify before implementation:
- [ ] Rust toolchain is available (`rustc --version`)
- [ ] Cargo is available (`cargo --version`)
- [ ] SQLx CLI is installed for migrations
- [ ] Dependencies are in `Cargo.toml`
- [ ] Migrations directory exists
- [ ] Build succeeds (`cargo build`)
- [ ] Tests pass (`cargo test`)

**Self-test**:
- [ ] Did I check all criteria?
- [ ] Are build commands correct?
- [ ] Do deployment steps match on-premises requirements?

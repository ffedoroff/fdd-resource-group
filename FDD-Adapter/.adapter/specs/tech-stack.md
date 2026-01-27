# Tech Stack

**Version**: 1.0  
**Last Updated**: 2026-01-27  
**Purpose**: Define technology stack for resource-group project

---

## Languages

**Rust**
- Primary language for all implementation
- Version: Rust stable (latest)
- Memory safety and performance characteristics

---

## Frameworks & Libraries

**HTTP Framework**:
- `axum` - Async web framework for REST API
- `tokio` - Async runtime

**Database**:
- `sqlx` - Async SQL toolkit with compile-time query checking
- `sqlite` - SQLite database (file-based, on-premises deployment)

**Serialization**:
- `serde` - Serialization/deserialization framework
- `serde_json` - JSON support

**Authentication**:
- Bearer token authentication (custom implementation)

**Error Handling**:
- RFC-9457 Problem Details format for API errors

---

## Tools

**Development**:
- Rust toolchain (`rustc`, `cargo`)
- SQLx CLI for database migrations
- OpenAPI tooling for contract generation

**Testing**:
- `cargo test` - Built-in Rust test framework
- SQLite for test database

---

## Source

**Discovered from**:
- `architecture/DESIGN.md` - Section C.1 (Domain Model), Section C.3 (API Contracts)
- `architecture/ADR/general/0001-fdd-resource-group-adr-initial-architecture.md` - Technology decisions
- Architecture layers specification (Rust/Axum/SQLite)

---

## Validation Checklist

Agent MUST verify before implementation:
- [ ] Rust toolchain is available (`rustc --version`)
- [ ] Cargo is available (`cargo --version`)
- [ ] SQLx CLI is installed for migrations
- [ ] Axum and SQLx dependencies are in `Cargo.toml`
- [ ] Tokio async runtime is configured

**Self-test**:
- [ ] Did I check all criteria?
- [ ] Are examples concrete and project-specific?
- [ ] Do technology choices match DESIGN.md?

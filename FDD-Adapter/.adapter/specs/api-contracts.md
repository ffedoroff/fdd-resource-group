# API Contracts

**Version**: 1.0  
**Last Updated**: 2026-01-27  
**Purpose**: Define API contract format and standards for resource-group REST API

---

## Overview

Resource-group uses **OpenAPI 3.0** specification for REST API contract definition.

**Philosophy**: 
- OpenAPI specification is the authoritative contract for external integrations
- Changes to API surface must be versioned and reviewed
- All errors returned in RFC-9457 Problem Details format

---

## Technology

**Format**: OpenAPI 3.0  
**Location**: `api/openapi.yaml` (to be created)  
**Version**: Tracked in OpenAPI `info.version` field

---

## API Endpoints

### Type Management

- `POST /types` - Create resource group type
- `GET /types/{type_code}` - Get resource group type
- `PATCH /types/{type_code}` - Update resource group type
- `DELETE /types/{type_code}` - Delete resource group type
- `GET /types` - List resource group types

### Group Management

- `POST /groups` - Create resource group
- `GET /groups/{group_id}` - Get resource group
- `PATCH /groups/{group_id}` - Update resource group
- `DELETE /groups/{group_id}` - Delete resource group
- `POST /groups/{group_id}/move` - Move subtree to new parent

### Hierarchy Queries

- `GET /groups/{group_id}/ancestors` - Get all ancestors (with depth/width constraints)
- `GET /groups/{group_id}/descendants` - Get all descendants (with depth/width constraints)

### Reference Management

- `POST /groups/{group_id}/references` - Create external resource reference
- `DELETE /groups/{group_id}/references/{reference_id}` - Delete reference
- `GET /groups/{group_id}/references` - List references

---

## Error Handling

**Format**: RFC-9457 Problem Details

**Error Shape**:
```json
{
  "type": "https://example.com/probs/validation-error",
  "title": "Validation Error",
  "status": 400,
  "detail": "Type code must be 1-63 characters",
  "instance": "/types/invalid-code"
}
```

**Status Codes**:
- `4xx` - Client errors (validation, authorization)
- `5xx` - Server errors (unexpected failures)

**Standard HTTP Headers**:
- `Location` - For created resources (201 Created)

---

## Authentication & Authorization

**Authentication**: Bearer token (all protected endpoints)

**Authorization**:
- Application-based authorization (verify application identity from token)
- Type owner checks (type owners can only modify their own types)

**Entry Points**:
- Clients obtain bearer token via external authentication service
- All protected endpoints require bearer token in `Authorization` header

---

## Versioning Strategy

**API Version**: Tracked in OpenAPI `info.version` field

**Compatibility**:
- Backwards-compatible changes preferred
- Breaking changes require version increment

---

## API Standards Compliance

**HyperSpot REST API Standards**: Must follow project REST API standards

**HTTP Methods**:
- `GET` - Retrieve resources
- `POST` - Create resources or perform actions
- `PATCH` - Update resources
- `DELETE` - Delete resources

**Response Formats**:
- JSON for request/response bodies
- RFC-9457 for error responses

---

## Source

**Discovered from**:
- `architecture/DESIGN.md` - Section C.3 (API Contracts)
- `architecture/PRD.md` - API requirements
- `fdd-resource-group-principle-stable-contracts` - Contract stability principle
- `fdd-resource-group-constraint-api-standards` - API standards constraint

---

## Validation Checklist

Agent MUST verify before implementation:
- [ ] OpenAPI specification exists at `api/openapi.yaml`
- [ ] All endpoints are documented in OpenAPI
- [ ] Error responses use RFC-9457 format
- [ ] Authentication is required for all protected endpoints
- [ ] Authorization checks are documented
- [ ] API version is tracked in OpenAPI `info.version`

**Self-test**:
- [ ] Did I check all criteria?
- [ ] Are endpoint paths correct?
- [ ] Do error formats match RFC-9457?
- [ ] Is authentication/authorization documented?

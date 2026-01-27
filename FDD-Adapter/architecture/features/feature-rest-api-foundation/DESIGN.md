# Feature Design: REST API Foundation

## A. Feature Context

**Feature ID**: `fdd-resource-group-feature-rest-api-foundation`

**Status**: 🔄 IN_DEVELOPMENT

### 1. Overview

This feature establishes the REST API infrastructure layer for the resource-group system. It provides HTTP server setup, authentication middleware, standardized error handling, and OpenAPI contract generation. This foundation enables all subsequent features to expose their functionality through a consistent, well-documented REST API.

### 2. Purpose

The REST API Foundation feature solves the problem of exposing resource group management operations through a standardized HTTP interface. It ensures all API endpoints follow consistent patterns for authentication, error handling, and API documentation. Without this foundation, other features cannot expose their functionality to external applications in a secure and maintainable way.

### 3. Actors

- `fdd-resource-group-actor-application-service` - External applications that consume the REST API to manage resource groups

### 4. References

- Overall Design: [DESIGN.md](../../DESIGN.md)
- Dependencies: None (this is the foundational feature)

## B. Actor Flows (FDL)

### Application Service Calls Protected Endpoint

- [x] **ID**: `fdd-resource-group-feature-rest-api-foundation-flow-authenticated-request`

<!-- fdd-id-content -->
**Actor**: `fdd-resource-group-actor-application-service`

**Success Scenarios**:
- Application provides valid bearer token and receives successful response
- Application receives RFC-9457 error response for invalid request

**Error Scenarios**:
- Missing or invalid bearer token results in 401 Unauthorized
- Expired token results in 401 Unauthorized
- Invalid request format results in 400 Bad Request with RFC-9457 details

**Steps**:
1. [ ] - `ph-1` - Application Service constructs HTTP request with Bearer token in Authorization header - `inst-construct-request` (client-side)
2. [x] - `ph-1` - API: HTTP request arrives at Axum HTTP server - `inst-receive-request`
3. [x] - `ph-2` - Authentication middleware extracts Bearer token from Authorization header - `inst-extract-token`
4. [x] - `ph-2` - **IF** Authorization header is missing - `inst-check-header-present`
   1. [x] - `ph-2` - API: RETURN 401 Unauthorized with RFC-9457 Problem Details (type: "https://example.com/probs/unauthorized", title: "Authentication Required") - `inst-return-401-missing`
5. [x] - `ph-2` - **ELSE IF** Bearer token format is invalid - `inst-check-token-format`
   1. [x] - `ph-2` - API: RETURN 401 Unauthorized with RFC-9457 Problem Details (type: "https://example.com/probs/invalid-token-format", title: "Invalid Token Format") - `inst-return-401-format`
6. [x] - `ph-2` - **ELSE** - `inst-validate-token`
   1. [x] - `ph-2` - DB: SELECT access_tokens WHERE token_hash = SHA256(token) AND expires_at > NOW() AND revoked_at IS NULL - `inst-db-lookup-token`
   2. [x] - `ph-2` - **IF** token not found or expired - `inst-check-token-valid`
      1. [x] - `ph-2` - API: RETURN 401 Unauthorized with RFC-9457 Problem Details (type: "https://example.com/probs/invalid-token", title: "Invalid or Expired Token") - `inst-return-401-invalid`
   3. [x] - `ph-2` - **ELSE** - `inst-token-valid`
      1. [x] - `ph-2` - Extract application_id from token record - `inst-extract-app-id`
      2. [x] - `ph-2` - Attach application_id to request context - `inst-attach-context`
      3. [x] - `ph-1` - Route request to handler based on HTTP method and path - `inst-route-request`
      4. [x] - `ph-1` - Handler processes request and generates response - `inst-process-handler`
      5. [x] - `ph-3` - **IF** handler returns error - `inst-check-error`
         1. [x] - `ph-3` - Convert error to RFC-9457 Problem Details format - `inst-format-error`
         2. [x] - `ph-3` - API: RETURN appropriate HTTP status code (4xx or 5xx) with RFC-9457 body - `inst-return-error`
      6. [x] - `ph-3` - **ELSE** - `inst-success`
         1. [x] - `ph-1` - API: RETURN 200 OK (or appropriate success status) with JSON response body - `inst-return-success`
<!-- fdd-id-content -->

### Application Service Receives Error Response

- [x] **ID**: `fdd-resource-group-feature-rest-api-foundation-flow-error-response`

<!-- fdd-id-content -->
**Actor**: `fdd-resource-group-actor-application-service`

**Success Scenarios**:
- Application receives RFC-9457 formatted error and can parse error details
- Application receives appropriate HTTP status code for error type

**Error Scenarios**:
- None (this flow handles error responses)

**Steps**:
1. [x] - `ph-3` - System detects error condition during request processing - `inst-detect-error`
2. [x] - `ph-3` - Categorize error type (validation, authorization, not found, server error) - `inst-categorize-error`
3. [x] - `ph-3` - **IF** error is validation error (400 Bad Request) - `inst-check-validation`
   1. [x] - `ph-3` - Format RFC-9457 Problem Details with type: "https://example.com/probs/validation-error", status: 400, detail: validation message - `inst-format-validation`
4. [x] - `ph-3` - **ELSE IF** error is authorization error (403 Forbidden) - `inst-check-authz`
   1. [x] - `ph-3` - Format RFC-9457 Problem Details with type: "https://example.com/probs/forbidden", status: 403, detail: authorization failure reason - `inst-format-authz`
5. [x] - `ph-3` - **ELSE IF** error is not found (404 Not Found) - `inst-check-not-found`
   1. [x] - `ph-3` - Format RFC-9457 Problem Details with type: "https://example.com/probs/not-found", status: 404, detail: resource identifier - `inst-format-not-found`
6. [x] - `ph-3` - **ELSE** (server error, 500 Internal Server Error) - `inst-server-error`
   1. [x] - `ph-3` - Format RFC-9457 Problem Details with type: "https://example.com/probs/internal-error", status: 500, detail: generic error message (no sensitive details) - `inst-format-server-error`
7. [x] - `ph-3` - API: RETURN HTTP response with Content-Type: application/problem+json and RFC-9457 body - `inst-return-error-response`
8. [ ] - `ph-1` - Application Service receives error response - `inst-receive-error` (client-side)
9. [ ] - `ph-1` - Application Service parses RFC-9457 Problem Details from response body - `inst-parse-error` (client-side)
<!-- fdd-id-content -->

## C. Algorithms (FDL)

### Authenticate Bearer Token

- [x] **ID**: `fdd-resource-group-feature-rest-api-foundation-algo-authenticate-token`

<!-- fdd-id-content -->
**Input**: Bearer token string from Authorization header

**Output**: Application ID if valid, error if invalid

**Steps**:
1. [x] - `ph-2` - Extract token string from "Bearer {token}" format - `inst-extract-token-string`
2. [x] - `ph-2` - **IF** token string is empty - `inst-check-empty`
   1. [x] - `ph-2` - **RETURN** error: "Missing bearer token" - `inst-return-empty-error`
3. [x] - `ph-2` - Compute SHA-256 hash of token string - `inst-hash-token`
4. [x] - `ph-2` - DB: SELECT application_id, expires_at, revoked_at FROM access_tokens WHERE token_hash = ? - `inst-db-select-token`
5. [x] - `ph-2` - **IF** no token record found - `inst-check-not-found`
   1. [x] - `ph-2` - **RETURN** error: "Invalid token" - `inst-return-invalid-error`
6. [x] - `ph-2` - **IF** revoked_at IS NOT NULL - `inst-check-revoked`
   1. [x] - `ph-2` - **RETURN** error: "Token revoked" - `inst-return-revoked-error`
7. [x] - `ph-2` - **IF** expires_at < current timestamp - `inst-check-expired`
   1. [x] - `ph-2` - **RETURN** error: "Token expired" - `inst-return-expired-error`
8. [x] - `ph-2` - **RETURN** application_id - `inst-return-app-id`
<!-- fdd-id-content -->

### Format RFC-9457 Problem Details

- [x] **ID**: `fdd-resource-group-feature-rest-api-foundation-algo-format-problem-details`

<!-- fdd-id-content -->
**Input**: Error type, HTTP status code, error detail message, optional instance URI

**Output**: RFC-9457 Problem Details JSON object

**Steps**:
1. [x] - `ph-3` - Initialize Problem Details object with required fields - `inst-init-object`
2. [x] - `ph-3` - Set "type" field to error type URI (e.g., "https://example.com/probs/validation-error") - `inst-set-type`
3. [x] - `ph-3` - Set "title" field to human-readable error title based on error type - `inst-set-title`
4. [x] - `ph-3` - Set "status" field to HTTP status code (integer) - `inst-set-status`
5. [x] - `ph-3` - Set "detail" field to error detail message - `inst-set-detail`
6. [x] - `ph-3` - **IF** instance URI is provided - `inst-check-instance`
   1. [x] - `ph-3` - Set "instance" field to instance URI - `inst-set-instance`
7. [x] - `ph-3` - **IF** error has additional context fields (e.g., validation field errors) - `inst-check-extensions`
   1. [x] - `ph-3` - Add extension fields to Problem Details object - `inst-add-extensions`
8. [x] - `ph-3` - Serialize Problem Details object to JSON - `inst-serialize-json`
9. [x] - `ph-3` - **RETURN** JSON string - `inst-return-json`
<!-- fdd-id-content -->

### Validate Request Body

- [x] **ID**: `fdd-resource-group-feature-rest-api-foundation-algo-validate-request`

<!-- fdd-id-content -->
**Input**: HTTP request body (JSON), expected schema

**Output**: Validated and parsed request data, or validation error

**Steps**:
1. [x] - `ph-1` - Parse JSON from request body - `inst-parse-json`
2. [x] - `ph-1` - **IF** JSON parsing fails - `inst-check-parse-error`
   1. [x] - `ph-3` - **RETURN** error: RFC-9457 Problem Details (type: "https://example.com/probs/invalid-json", status: 400, detail: "Invalid JSON format") - `inst-return-json-error`
3. [x] - `ph-1` - Validate JSON structure matches expected schema - `inst-validate-schema`
4. [x] - `ph-1` - **IF** schema validation fails - `inst-check-schema-error`
   1. [x] - `ph-3` - Collect all validation errors - `inst-collect-errors`
   2. [x] - `ph-3` - Format RFC-9457 Problem Details with validation errors in extensions field - `inst-format-validation-errors`
   3. [x] - `ph-3` - **RETURN** error: RFC-9457 Problem Details (type: "https://example.com/probs/validation-error", status: 400) - `inst-return-validation-error`
5. [x] - `ph-1` - **RETURN** validated request data - `inst-return-valid-data`
<!-- fdd-id-content -->

### Generate OpenAPI Specification

- [x] **ID**: `fdd-resource-group-feature-rest-api-foundation-algo-generate-openapi`

<!-- fdd-id-content -->
**Input**: Route definitions, request/response schemas, authentication configuration

**Output**: OpenAPI 3.0 specification document (YAML or JSON)

**Steps**:
1. [x] - `ph-4` - Initialize OpenAPI document with info section (title, version, description) - `inst-init-openapi`
2. [x] - `ph-4` - Add servers section with base URL configuration - `inst-add-servers`
3. [x] - `ph-4` - Add security schemes section with Bearer token authentication scheme - `inst-add-security-schemes`
4. [x] - `ph-4` - Add global security requirement (Bearer token) - `inst-add-global-security`
5. [x] - `ph-4` - **FOR EACH** route definition - `inst-for-each-route`
   1. [x] - `ph-4` - Extract HTTP method and path - `inst-extract-method-path`
   2. [x] - `ph-4` - Add path item to paths section - `inst-add-path-item`
   3. [x] - `ph-4` - Add operation (GET, POST, etc.) to path item - `inst-add-operation`
   4. [x] - `ph-4` - Add operation ID, summary, description - `inst-add-operation-docs`
   5. [x] - `ph-4` - **IF** operation has request body - `inst-check-request-body`
      1. [x] - `ph-4` - Add requestBody with content type application/json and schema reference - `inst-add-request-body`
   6. [x] - `ph-4` - **FOR EACH** response status code - `inst-for-each-response`
      1. [x] - `ph-4` - Add response definition with description - `inst-add-response`
      2. [x] - `ph-4` - **IF** response has body - `inst-check-response-body`
         1. [x] - `ph-4` - Add content section with application/json schema - `inst-add-response-content`
      3. [x] - `ph-4` - **IF** response is error (4xx, 5xx) - `inst-check-error-response`
         1. [x] - `ph-4` - Add content section with application/problem+json schema (RFC-9457) - `inst-add-problem-details-schema`
6. [x] - `ph-4` - Add components/schemas section with all referenced schemas - `inst-add-schemas`
7. [x] - `ph-4` - Add components/responses section with common error responses (400, 401, 403, 404, 500) - `inst-add-common-responses`
8. [x] - `ph-4` - Serialize OpenAPI document to YAML format - `inst-serialize-yaml`
9. [x] - `ph-4` - **RETURN** OpenAPI YAML document - `inst-return-openapi`
<!-- fdd-id-content -->

## D. States (FDL)

### HTTP Server State Machine

- [x] **ID**: `fdd-resource-group-feature-rest-api-foundation-state-server`

<!-- fdd-id-content -->
**States**: INITIALIZING, READY, HANDLING_REQUEST, ERROR, SHUTTING_DOWN

**Initial State**: INITIALIZING

**Transitions**:
1. [x] - `ph-1` - **FROM** INITIALIZING **TO** READY **WHEN** HTTP server successfully binds to port and routes are registered - `inst-transition-init-ready`
2. [ ] - `ph-1` - **FROM** READY **TO** HANDLING_REQUEST **WHEN** HTTP request arrives at server - `inst-transition-ready-handling`
3. [ ] - `ph-1` - **FROM** HANDLING_REQUEST **TO** READY **WHEN** request processing completes (success or error) - `inst-transition-handling-ready`
4. [ ] - `ph-1` - **FROM** HANDLING_REQUEST **TO** ERROR **WHEN** unrecoverable error occurs during request processing - `inst-transition-handling-error`
5. [ ] - `ph-1` - **FROM** ERROR **TO** READY **WHEN** error is logged and server continues operation - `inst-transition-error-ready`
6. [ ] - `ph-1` - **FROM** READY **TO** SHUTTING_DOWN **WHEN** shutdown signal received - `inst-transition-ready-shutdown`
7. [ ] - `ph-1` - **FROM** SHUTTING_DOWN **TO** INITIALIZING **WHEN** server shutdown completes (for restart scenarios) - `inst-transition-shutdown-init`
<!-- fdd-id-content -->

## E. Requirements

### HTTP Server and Routing Setup

- [x] **ID**: `fdd-resource-group-feature-rest-api-foundation-req-http-server`

<!-- fdd-id-content -->
**Status**: ✅ IMPLEMENTED

**Description**: The system SHALL provide an HTTP server using Axum framework that listens on a configurable port (default: 8080). The server SHALL register routes for all resource group operations. The server SHALL handle HTTP requests and route them to appropriate handlers based on HTTP method and path.

**Implementation details**:
- API: HTTP server exposes REST endpoints using Axum 0.7 framework. Server listens on configurable port (default: 8080). Routes registered: GET/POST/PATCH/DELETE /types, GET/POST/PATCH/DELETE /groups, POST /groups/{id}/move, GET /groups/{id}/ancestors, GET /groups/{id}/descendants, POST/DELETE/GET /groups/{id}/references, GET /openapi.yaml. All endpoints return JSON responses (application/json) or RFC-9457 errors (application/problem+json)
- DB: HTTP server does not directly access database. Database access occurs through downstream handlers and middleware (authentication middleware queries access_tokens table)
- HTTP server uses Axum 0.7 framework
- Server listens on port configured via environment variable (default: 8080)
- Routes are registered for: /types, /groups, /groups/{id}/ancestors, /groups/{id}/descendants, /groups/{id}/references
- Request routing uses Axum Router with method-based handlers
- Server runs on Tokio async runtime

**References**:
- [Application Service Calls Protected Endpoint](#application-service-calls-protected-endpoint)

**Implements**:
- `fdd-resource-group-feature-rest-api-foundation-flow-authenticated-request`

**Phases**:
- [x] `ph-1`: HTTP server initialization, route registration, request handling
<!-- fdd-id-content -->

### Bearer Token Authentication Middleware

- [x] **ID**: `fdd-resource-group-feature-rest-api-foundation-req-authentication`

<!-- fdd-id-content -->
**Status**: ✅ IMPLEMENTED

**Description**: The system SHALL require Bearer token authentication for all protected endpoints. The authentication middleware SHALL extract the Bearer token from the Authorization header, validate it against the access_tokens table, and attach the application_id to the request context. The middleware SHALL return 401 Unauthorized with RFC-9457 Problem Details if authentication fails.

**Implementation details**:
- API: Authentication middleware intercepts all HTTP requests. Extracts Bearer token from Authorization header. Returns 401 Unauthorized with RFC-9457 Problem Details (Content-Type: application/problem+json) if authentication fails. Attaches application_id to request context for successful authentications
- DB: Token validation queries access_tokens table: SELECT application_id, expires_at, revoked_at FROM access_tokens WHERE token_hash = SHA256(token). Token hash is computed using SHA-256 algorithm. Checks token expiration (expires_at > NOW()) and revocation status (revoked_at IS NULL)
- Authentication middleware runs before route handlers
- Middleware extracts token from "Authorization: Bearer {token}" header
- Token validation uses SHA-256 hash lookup in access_tokens table
- Validated application_id is stored in request extensions for downstream handlers
- Authentication errors return RFC-9457 Problem Details format

**References**:
- [Application Service Calls Protected Endpoint](#application-service-calls-protected-endpoint)
- [Authenticate Bearer Token](#authenticate-bearer-token)

**Implements**:
- `fdd-resource-group-feature-rest-api-foundation-flow-authenticated-request`
- `fdd-resource-group-feature-rest-api-foundation-algo-authenticate-token`

**Phases**:
- [x] `ph-1`: HTTP request interception, Authorization header extraction
- [x] `ph-2`: Authentication middleware implementation, token validation, request context attachment
<!-- fdd-id-content -->

### RFC-9457 Problem Details Error Formatting

- [x] **ID**: `fdd-resource-group-feature-rest-api-foundation-req-error-formatting`

<!-- fdd-id-content -->
**Status**: ✅ IMPLEMENTED

**Description**: The system SHALL return all errors in RFC-9457 Problem Details format. Error responses SHALL include type, title, status, detail, and optionally instance fields. The Content-Type header SHALL be "application/problem+json". Error responses SHALL use appropriate HTTP status codes (4xx for client errors, 5xx for server errors).

**Implementation details**:
- API: Error conversion layer transforms all application errors to RFC-9457 Problem Details format. Error responses use Content-Type: application/problem+json header. Standard error type URIs: "https://example.com/probs/validation-error" (400), "https://example.com/probs/unauthorized" (401), "https://example.com/probs/forbidden" (403), "https://example.com/probs/not-found" (404), "https://example.com/probs/internal-error" (500). Error responses include type, title, status, detail, and optional instance fields in JSON body
- DB: Error formatting does not directly access database. Errors may originate from database operations in downstream handlers, but error formatting itself is stateless and does not query database
- Error conversion layer transforms application errors to RFC-9457 format
- Error responses use Content-Type: application/problem+json
- Standard error types: validation-error, unauthorized, forbidden, not-found, internal-error
- Error responses include appropriate HTTP status codes (400, 401, 403, 404, 500)
- Server errors do not expose sensitive implementation details

**References**:
- [Application Service Receives Error Response](#application-service-receives-error-response)
- [Format RFC-9457 Problem Details](#format-rfc-9457-problem-details)

**Implements**:
- `fdd-resource-group-feature-rest-api-foundation-flow-error-response`
- `fdd-resource-group-feature-rest-api-foundation-algo-format-problem-details`

**Phases**:
- [x] `ph-1`: Error detection and categorization in request handlers
- [x] `ph-3`: Error conversion layer, RFC-9457 formatting, error type mapping
<!-- fdd-id-content -->

### OpenAPI Specification Generation

- [x] **ID**: `fdd-resource-group-feature-rest-api-foundation-req-openapi`

<!-- fdd-id-content -->
**Status**: ✅ IMPLEMENTED

**Description**: The system SHALL provide an OpenAPI 3.0 specification that describes all REST API endpoints. The specification SHALL include request/response schemas, authentication requirements, and error response formats. The specification SHALL be accessible via a GET endpoint (e.g., /openapi.yaml) and SHALL be used as the authoritative contract for API clients.

**Implementation details**:
- API: OpenAPI specification accessible via GET /openapi.yaml endpoint. Specification describes all REST API endpoints with request/response schemas. Includes Bearer token security scheme definition. Includes RFC-9457 Problem Details schema for error responses. Specification version tracked in info.version field. Content-Type: application/yaml or application/json
- DB: OpenAPI specification generation does not access database. Specification is generated statically from route definitions and schema metadata. Database schema information may be referenced in OpenAPI schemas but is not queried during specification generation
- OpenAPI specification generated from route definitions and schemas
- Specification includes all endpoints: /types, /groups, /groups/{id}/ancestors, /groups/{id}/descendants, /groups/{id}/references
- Specification includes Bearer token security scheme
- Specification includes RFC-9457 Problem Details schema for error responses
- Specification accessible via GET /openapi.yaml endpoint
- Specification version tracked in info.version field

**References**:
- [Generate OpenAPI Specification](#generate-openapi-specification)

**Implements**:
- `fdd-resource-group-feature-rest-api-foundation-algo-generate-openapi`

**Phases**:
- [x] `ph-1`: Route discovery and endpoint enumeration
- [x] `ph-4`: OpenAPI specification generation, schema definitions, endpoint documentation
<!-- fdd-id-content -->

### Request Validation

- [x] **ID**: `fdd-resource-group-feature-rest-api-foundation-req-request-validation`

<!-- fdd-id-content -->
**Status**: ✅ IMPLEMENTED

**Description**: The system SHALL validate all incoming request bodies against expected JSON schemas. Validation failures SHALL return 400 Bad Request with RFC-9457 Problem Details including field-level validation errors. The system SHALL parse JSON request bodies and validate required fields, data types, and constraints.

**Implementation details**:
- API: Request validation extractor (`ValidatedJson<T>`) validates incoming request bodies. Parses JSON from request body (Content-Type: application/json). Returns 400 Bad Request with RFC-9457 Problem Details (Content-Type: application/problem+json) if JSON parsing fails or schema validation fails. Field-level validation errors included in RFC-9457 extensions field (e.g., "errors": [{"field": "name", "message": "missing field `name`"}]). ValidatedJson extractor can be used in handlers like `axum::extract::Json<T>` but provides RFC-9457 error responses
- DB: Request validation does not access database. Validation is performed against JSON schema definitions using serde deserialization and does not require database queries. Database validation (e.g., uniqueness checks) occurs in downstream handlers after request validation passes
- Request validation extractor validates JSON structure during deserialization
- JSON parsing with error handling for malformed JSON (returns RFC-9457 with type "https://example.com/probs/invalid-json")
- Schema validation using serde DeserializeOwned trait
- Field-level validation errors extracted from serde error messages and included in RFC-9457 extensions field
- Validation errors return 400 Bad Request with detailed error information in RFC-9457 format
- Content-Type validation ensures request body is application/json

**References**:
- [Validate Request Body](#validate-request-body)

**Implements**:
- `fdd-resource-group-feature-rest-api-foundation-algo-validate-request`

**Phases**:
- [x] `ph-1`: JSON parsing, schema validation, error collection and formatting
<!-- fdd-id-content -->

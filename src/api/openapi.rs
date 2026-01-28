// @fdd-algo:fdd-resource-group-feature-rest-api-foundation-algo-generate-openapi:ph-4
// @fdd-req:fdd-resource-group-feature-rest-api-foundation-req-openapi:ph-4
// fdd-begin fdd-resource-group-feature-rest-api-foundation-algo-generate-openapi:ph-4:inst-init-openapi
// fdd-begin fdd-resource-group-feature-rest-api-foundation-req-openapi:ph-4:inst-init-openapi
use axum::{
    http::StatusCode,
    response::IntoResponse,
};
use serde::{Deserialize, Serialize};
use serde_json::json;

/// OpenAPI 3.0 specification for resource-group API
#[derive(Debug, Serialize, Deserialize)]
pub struct OpenApiSpec {
    pub openapi: String,
    pub info: Info,
    pub servers: Vec<Server>,
    pub paths: serde_json::Value,
    pub components: Components,
    pub security: Vec<SecurityRequirement>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct Info {
    pub title: String,
    pub version: String,
    pub description: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct Server {
    pub url: String,
    pub description: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct Components {
    pub schemas: serde_json::Value,
    pub security_schemes: serde_json::Value,
    pub responses: serde_json::Value,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct SecurityRequirement {
    #[serde(rename = "bearerAuth")]
    pub bearer_auth: Vec<String>,
}

impl OpenApiSpec {
    /// Generate OpenAPI 3.0 specification
    pub fn generate() -> Self {
        Self {
            openapi: "3.0.0".to_string(),
            info: Info {
                title: "Resource Group API".to_string(),
                version: "0.1.0".to_string(),
                description: "REST API for managing hierarchical resource groups with type validation and efficient hierarchy queries".to_string(),
            },
            servers: vec![Server {
                url: "http://localhost:8080".to_string(),
                description: "Local development server".to_string(),
            }],
            paths: json!({
                "/health": {
                    "get": {
                        "operationId": "healthCheck",
                        "summary": "Health check endpoint",
                        "description": "Returns OK if the server is running",
                        "tags": ["Health"],
                        "responses": {
                            "200": {
                                "description": "Server is healthy",
                                "content": {
                                    "text/plain": {
                                        "schema": {
                                            "type": "string",
                                            "example": "OK"
                                        }
                                    }
                                }
                            }
                        }
                    }
                },
                "/openapi.yaml": {
                    "get": {
                        "operationId": "getOpenApiSpec",
                        "summary": "Get OpenAPI specification",
                        "description": "Returns the OpenAPI 3.0 specification for this API",
                        "tags": ["OpenAPI"],
                        "responses": {
                            "200": {
                                "description": "OpenAPI specification",
                                "content": {
                                    "application/yaml": {
                                        "schema": {
                                            "type": "string"
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }),
            components: Components {
                schemas: json!({
                    "ProblemDetails": {
                        "type": "object",
                        "required": ["type", "title", "status", "detail"],
                        "properties": {
                            "type": {
                                "type": "string",
                                "format": "uri",
                                "description": "A URI reference that identifies the problem type",
                                "example": "https://example.com/probs/validation-error"
                            },
                            "title": {
                                "type": "string",
                                "description": "A short, human-readable summary of the problem type",
                                "example": "Validation Error"
                            },
                            "status": {
                                "type": "integer",
                                "format": "int32",
                                "description": "The HTTP status code",
                                "example": 400
                            },
                            "detail": {
                                "type": "string",
                                "description": "A human-readable explanation specific to this occurrence of the problem",
                                "example": "Type code must be 1-63 characters"
                            },
                            "instance": {
                                "type": "string",
                                "format": "uri",
                                "description": "A URI reference that identifies the specific occurrence of the problem",
                                "example": "/types/invalid-code"
                            }
                        }
                    }
                }),
                security_schemes: json!({
                    "bearerAuth": {
                        "type": "http",
                        "scheme": "bearer",
                        "bearerFormat": "JWT",
                        "description": "Bearer token authentication. Token must be provided in Authorization header as 'Bearer <token>'"
                    }
                }),
                responses: json!({
                    "BadRequest": {
                        "description": "Bad Request - Validation error",
                        "content": {
                            "application/problem+json": {
                                "schema": {
                                    "$ref": "#/components/schemas/ProblemDetails"
                                },
                                "example": {
                                    "type": "https://example.com/probs/validation-error",
                                    "title": "Validation Error",
                                    "status": 400,
                                    "detail": "Type code must be 1-63 characters"
                                }
                            }
                        }
                    },
                    "Unauthorized": {
                        "description": "Unauthorized - Authentication required or invalid token",
                        "content": {
                            "application/problem+json": {
                                "schema": {
                                    "$ref": "#/components/schemas/ProblemDetails"
                                },
                                "example": {
                                    "type": "https://example.com/probs/unauthorized",
                                    "title": "Authentication Required",
                                    "status": 401,
                                    "detail": "Missing Authorization header"
                                }
                            }
                        }
                    },
                    "Forbidden": {
                        "description": "Forbidden - Insufficient permissions",
                        "content": {
                            "application/problem+json": {
                                "schema": {
                                    "$ref": "#/components/schemas/ProblemDetails"
                                },
                                "example": {
                                    "type": "https://example.com/probs/forbidden",
                                    "title": "Forbidden",
                                    "status": 403,
                                    "detail": "You do not have permission to perform this action"
                                }
                            }
                        }
                    },
                    "NotFound": {
                        "description": "Not Found - Resource does not exist",
                        "content": {
                            "application/problem+json": {
                                "schema": {
                                    "$ref": "#/components/schemas/ProblemDetails"
                                },
                                "example": {
                                    "type": "https://example.com/probs/not-found",
                                    "title": "Not Found",
                                    "status": 404,
                                    "detail": "Resource with id 'xyz' not found"
                                }
                            }
                        }
                    },
                    "InternalServerError": {
                        "description": "Internal Server Error",
                        "content": {
                            "application/problem+json": {
                                "schema": {
                                    "$ref": "#/components/schemas/ProblemDetails"
                                },
                                "example": {
                                    "type": "https://example.com/probs/internal-error",
                                    "title": "Internal Server Error",
                                    "status": 500,
                                    "detail": "An unexpected error occurred"
                                }
                            }
                        }
                    }
                }),
            },
            security: vec![SecurityRequirement {
                bearer_auth: vec![],
            }],
        }
    }

    /// Serialize OpenAPI spec to YAML
    pub fn to_yaml(&self) -> Result<String, serde_yaml::Error> {
        serde_yaml::to_string(self)
    }

    /// Serialize OpenAPI spec to JSON
    pub fn to_json(&self) -> Result<String, serde_json::Error> {
        serde_json::to_string_pretty(self)
    }
}

/// Handler for GET /openapi.yaml endpoint
pub async fn get_openapi_spec() -> impl IntoResponse {
    let spec = OpenApiSpec::generate();
    match spec.to_yaml() {
        Ok(yaml) => (
            StatusCode::OK,
            [("content-type", "application/yaml")],
            yaml,
        )
            .into_response(),
        Err(e) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            [("content-type", "application/problem+json")],
            json!({
                "type": "https://example.com/probs/internal-error",
                "title": "Internal Server Error",
                "status": 500,
                "detail": format!("Failed to generate OpenAPI spec: {}", e)
            })
            .to_string(),
        )
            .into_response(),
    }
}
// fdd-end fdd-resource-group-feature-rest-api-foundation-req-openapi:ph-4:inst-init-openapi
// fdd-end fdd-resource-group-feature-rest-api-foundation-algo-generate-openapi:ph-4:inst-init-openapi

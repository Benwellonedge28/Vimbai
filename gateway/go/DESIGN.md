# Design Document: api-gateway

> **Historical outline.** [GO-GATEWAY-DESIGN.md](GO-GATEWAY-DESIGN.md) is the design. The gateway is written in Go; the Python references below are out of date.

## 1. Overview
The `api-gateway` is a microservice within the Vimbai Financial Accounting Platform. It is responsible for handling specific financial logic, data processing, or integration tasks related to its domain.

## 2. Architecture
- **Framework:** FastAPI (Python) or Gin/Standard Library (Go)
- **Communication:** RESTful JSON APIs over HTTP
- **Deployment:** Containerised via Docker, orchestrated via Kubernetes
- **Observability:** Structured logging via Structlog, metrics via Prometheus

## 3. Key Components
- **API Layer:** Handles incoming HTTP requests and input validation.
- **Service Layer:** Contains the core business logic and financial calculations.
- **Data Access Layer:** Manages interactions with databases or external systems (if applicable).

## 4. Endpoints
- `GET /health`: Health check endpoint for load balancers and Kubernetes probes.
- Other domain-specific endpoints are defined in the OpenAPI schema (`/docs`).

## 5. Error Handling
The service uses standard HTTP status codes:
- `200 OK` / `201 Created` for successful operations
- `400 Bad Request` for validation errors or invalid financial inputs
- `401 Unauthorized` / `403 Forbidden` for missing or insufficient credentials
- `404 Not Found` when requested resources do not exist
- `500 Internal Server Error` for unexpected failures

## 6. Security
- All endpoints (except `/health`) require a valid JWT token issued by the identity door (`/identity`).
- Data is encrypted in transit via TLS.


## Implementation upgrade

Separate deployment architecture health from active domain readiness and the independent status of each optional dependency; catalogue size and a live listener cannot qualify service readiness.

## Proposed acceptance (NotRun)

In an offline fixture, calculation service and local gateway are up but optional bus unavailable. Show calculation routes ready only if probed, event route unavailable and gateway live.

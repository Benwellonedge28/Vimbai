Worked for 1m 28s

### VIMBAI GO GATEWAY — COMPREHENSIVE SYSTEM DESIGN

Target directory: `gateway/go/` Existing design document: `gateway/go/DESIGN.md` Go module: `vimbai/api-gateway` Architectural layer: Network ingress and infrastructure Implementation language: Go Target design readiness: D4 Design strategy: Expand the existing design document and implementation without duplicating other components, including Ledger Core, Rust Gateway, Wire, Runtime and Security.

Repository: [Benwellonedge28/Vimbai](https://github.com/Benwellonedge28/Vimbai?utm_source=chatgpt.com)

### PART I — Repository inspection

### 1\. Verified repository baseline

I accessed the actual Vimbai repository through the Repository Manager and established the following inspection commit:

```text
cda9b606df786d3938eb6aa18e535f68c9856e6b
```

The Go Gateway already exists as a standalone Go module. Technically, it is not a Rust crate.

It must remain distinct from:

```text
gateway/go/
rust/crates/adapters/gateway/
rust/crates/adapters/wire/
rust/crates/adapters/database/
```

Each component must have a clearly defined responsibility.

### 2\. Existing directory structure

The inspected repository contains 22 directory and file entries:

```text
gateway/go/
├── .dockerignore
├── DESIGN.md
├── README.md
├── go.mod
├── go.sum
├── main.go
├── main_test.go
├── events.go
│
├── config/
│   ├── config.go
│   └── services.json
│
├── middleware/
│   ├── auth.go
│   ├── auth_test.go
│   ├── book_context.go
│   ├── book_context_test.go
│   ├── circuit_breaker.go
│   ├── ratelimit.go
│   └── retry.go
│
└── utils/
    ├── jwt.go
    └── jwt_test.go
```

### 3\. Existing implementation inventory

| File                          | Size         |
| ----------------------------- | ------------ |
| DESIGN.md                     | 1,520 bytes  |
| README.md                     | 5,695 bytes  |
| main.go                       | 12,887 bytes |
| events.go                     | 4,434 bytes  |
| config/config.go              | 6,100 bytes  |
| config/services.json          | 30,106 bytes |
| middleware/auth.go            | 2,308 bytes  |
| middleware/book_context.go    | 4,303 bytes  |
| middleware/circuit_breaker.go | 2,720 bytes  |
| middleware/ratelimit.go       | 9,221 bytes  |
| middleware/retry.go           | 3,387 bytes  |
| utils/jwt.go                  | 1,701 bytes  |

The repository also contains existing authentication, Book context, JWT and main-package tests.

### 4\. Existing dependencies

The actual `go.mod` specifies Go 1.26.0.

| Direct dependency   | Existing purpose |
| ------------------- | ---------------- |
| labstack/echo/v4    | HTTP framework   |
| golang-jwt/jwt/v5   | JWT processing   |
| cenkalti/backoff/v4 | Retry backoff    |
| sony/gobreaker      | Circuit breaking |

The existing implementation should be expanded using these dependencies where appropriate, rather than introducing competing implementations unnecessarily.

### 5\. Problems in the existing design document

I read the complete existing `gateway/go/DESIGN.md`.

It is a generic six-section document that describes the Gateway as potentially containing:

* Financial logic.

* Financial calculations.

* Business logic.

* Database access.

* Python FastAPI or Go Gin implementations.

These descriptions conflict with the actual Go module and its more specific README.

The actual Gateway uses Echo, and its README explicitly states:

> No financial logic: no calculation, no ledger posting, no settlement.

The existing design document must therefore be corrected and expanded in place.

| Existing design description               | Required correction                           |
| ----------------------------------------- | --------------------------------------------- |
| FastAPI or Gin                            | Existing Go Echo implementation               |
| Financial logic                           | Explicitly prohibited                         |
| Financial calculations                    | Authoritative Rust calculation components     |
| Core business logic                       | Application and domain crates                 |
| Database access layer                     | Database adapters and authoritative services  |
| Generic microservice                      | Network ingress and reverse proxy             |
| Every endpoint except health requires JWT | Explicit route-specific authentication policy |
| Kubernetes-oriented deployment            | Deployment-independent architecture           |
| Generic OpenAPI endpoint description      | Authoritative generated service catalogue     |

The existing `DESIGN.md` shall remain the master design document. A competing master design document should not be created.

### 6\. Verified authentication implementation

The existing `middleware/auth.go` and `utils/jwt.go` implement:

* Bearer-token authentication.

* JWT signature validation.

* Token expiration checks when expiration is present.

* Subject extraction.

* Compatibility with legacy `user_id` claims.

* Refresh-token rejection.

* Removal of client-supplied user identity headers.

* Forwarding of authenticated user context.

The following headers are currently generated by the Gateway:

```text
X-User-ID
X-Username
X-User-Role
X-User-Permissions
```

Removing client-supplied identity headers before forwarding is an important existing security protection that must be preserved.

However, the inspected implementation requires further strengthening.

| Existing behaviour                              | Required improvement                                     |
| ----------------------------------------------- | -------------------------------------------------------- |
| Public-route detection using strings.HasPrefix  | Exact route-boundary and method-aware authentication     |
| Shared JWT secret                               | Approved key-distribution and rotation architecture      |
| Expiration checked when present                 | Mandatory expiration where required by the token profile |
| Refresh tokens explicitly rejected              | Explicit allowlist of accepted token purposes            |
| JWT parser without explicit algorithm allowlist | Approved algorithm enforcement                           |
| Legacy user_id and standard sub supported       | Reject conflicting identity claims                       |
| Role and permission claims forwarded            | Treat as evidence, not unconditional current authority   |
| Token validation errors returned to callers     | Sanitized external errors                                |

Platform Identity shall remain authoritative for authentication semantics. Security shall remain authoritative for trust requirements.

### 7\. Verified Book context implementation

The existing `middleware/book_context.go`:

* Reads `X-Book-ID`.

* Obtains the authenticated user identity.

* Looks up membership through the `/book-sync` service.

* Caches membership information.

* Injects the Book role and tier.

* Rejects requests when membership cannot be established.

The existing membership cache uses:

```go
const bookMembershipCacheTTL = 60 * time.Second
```

The cache uses a mutex-protected map keyed by a concatenation of user and Book identifiers.

### Required corrections

* Client-supplied `X-Book-Role` and `X-Book-Tier` must always be stripped before trusted context is constructed.

* Membership-cache expiration must be configurable.

* Revocation must not depend exclusively on waiting for the cache to expire.

* Expired entries must be removed to prevent indefinite memory growth.

* Cache keys must be structurally unambiguous.

* Book identifiers must be validated and safely encoded into upstream request paths.

* Organisation membership and Book membership must follow the authoritative Tenancy contract.

* A request without a Book identifier must not automatically receive unrestricted user-scoped access.

* Failure to configure the Book authority service must not silently disable mandatory Book enforcement.

The Go Gateway must not become a second implementation of Books, Tenancy, RBAC or ABAC.

### 8\. Verified reverse-proxy implementation

The existing `main.go` contains:

```go
type ProxyResilienceHandler struct {
    proxy        *httputil.ReverseProxy
    cb           *gobreaker.CircuitBreaker
    retryCfg     middleware.RetryConfig
    authRequired bool
    routePath    string
}
```

It implements:

* Reverse proxying.

* Request-body buffering.

* Response-body recording.

* Exponential retry backoff.

* Circuit breaking.

* Route-prefix handling.

* API version aliases.

* CORS.

* Rate-limiting integration.

* Authentication middleware.

* Book context middleware.

* Autonomous Book event emission.

These capabilities provide an existing foundation for a powerful ingress Gateway, but several behaviours must be corrected before production readiness.

### 9\. Critical existing request-buffering problem

The existing proxy handler reads the complete request body:

```go
reqBodyBytes, err := io.ReadAll(c.Request().Body)
```

This happens before the handler determines whether resilience processing is necessary.

Authenticated responses are also recorded into an in-memory `bytes.Buffer`.

Consequently, large uploads and downloads can consume memory proportional to the complete payload.

This is unsuitable for Vimbai's proposed:

* Encrypted Book containers.

* Large financial datasets.

* Document uploads.

* Multimodal streams.

* OCR+ ingestion.

* Backup and restoration packages.

* Continuous financial report exports.

* Offline synchronisation packages.

The expanded Gateway must support bounded-memory streaming, backpressure and configurable request admission.

### 10\. Critical existing retry problem

The inspected proxy implementation retries configured HTTP failure statuses without establishing whether the underlying operation is safe to repeat.

A financial write may have committed successfully even though the response was lost.

Client submits financial transaction

Gateway forwards request

Transaction committed

Authoritative financial engine

Response lost

Network failure or timeout

Unsafe retry

Potential duplicate financial effect

Safe reconciliation

Resolve the original operation identity

The Gateway shall never assume that an unsuccessful network response means that a financial operation failed to commit.

Durable financial idempotency remains the responsibility of the authoritative application and commitment mechanisms.

### 11\. Critical existing event-emission problem

The complete `events.go` implements autonomous Book event emission after proxied write requests.

It infers event types from HTTP methods and URL substrings:

```go
case strings.Contains(reqPath, "/journal"):
    return "accounting.journal_entry." + action
case strings.Contains(reqPath, "/transaction"):
    return "banking.transaction." + action
```

It then launches a background goroutine to publish an event to the message bus.

This introduces several architectural problems:

* HTTP methods do not establish actual business outcomes.

* URL substrings do not establish authoritative event semantics.

* A successful HTTP response does not necessarily establish financial commitment.

* A redirect or pending operation could be interpreted as a completed write.

* Events can be lost when the Gateway terminates.

* Event publication may duplicate authoritative domain events.

* Unbounded background goroutines can exhaust resources.

* The original bearer credential is forwarded to the event-publishing request.

Authoritative financial and business events must originate from the components that establish the actual business outcome, not from the Go Gateway.

The existing `events.go` shall be migrated into non-authoritative ingress telemetry or retired after authoritative event publication is reconciled.

### 12\. Other verified infrastructure concerns

| Existing behaviour                                         | Required correction                                            |
| ---------------------------------------------------------- | -------------------------------------------------------------- |
| Wildcard CORS origins                                      | Deployment-specific origin policy                              |
| Internal identity headers permitted in CORS                | Remove unnecessary client access to trusted headers            |
| Existing forwarded-IP headers appended                     | Explicit trusted-proxy boundary                                |
| Circuit breakers shared by upstream URL                    | Failure-isolation groups based on actual dependency boundaries |
| Ordinary upstream errors can count as breaker failures     | Distinguish caller errors from upstream failures               |
| Resilience enabled according to authentication requirement | Independent operation-specific resilience policy               |
| Per-route HTTP transports                                  | Managed connection pools                                       |
| Fixed transport timeout and connection settings            | Validated deployment configuration                             |
| /v1 aliases registered separately                          | Consistent version-aware route and authentication resolution   |
| Basic Echo startup                                         | Managed server lifecycle and graceful shutdown                 |

These findings are based on the actual inspected source, not a hypothetical Gateway implementation.

### 13\. Verified configuration architecture

The existing `config/config.go` defines:

```go
type Route struct {
    Path               string
    TargetURL          string
    AuthRequired       bool
    RateLimitPerSecond int
    RateLimitBurst     int
    StripPrefix        bool
}
```

The existing configuration loads:

* Gateway listening port.

* JWT secret.

* Identity service address.

* Rate-limit configuration.

* Route-specific rate-limit overrides.

* Dynamic service routes from `config/services.json`.

The `/identity` route is statically configured, while the remaining service routes are loaded from the shared service catalogue.

This catalogue-driven architecture shall be preserved and strengthened.

### Configuration weaknesses

| Finding                                               | Required correction                                     |
| ----------------------------------------------------- | ------------------------------------------------------- |
| Missing catalogue produces a warning and empty routes | Mandatory catalogue validation before readiness         |
| Invalid catalogue produces no dynamic routes          | Reject invalid configuration                            |
| Missing authentication field defaults to false        | Explicit authentication classification required         |
| Missing prefix-stripping field defaults to true       | Explicit, validated path transformation                 |
| Invalid numeric configuration falls back to defaults  | Strict production configuration validation              |
| JWT secret may be empty at configuration loading      | Reject insecure production configuration                |
| Entire /identity prefix marked public                 | Method-and-operation-specific identity admission        |
| Configuration loaded only at startup                  | Validated configuration snapshots and controlled reload |

The inspected portion of `services.json` confirms that numerous routes point to the same calculation engine at `http://calculation-api:8099`.

This reinforces the requirement that service identity, route identity and deployment address must be treated as separate concepts.

### 14\. Verified rate-limiting implementation

The existing `middleware/ratelimit.go` implements:

* Token-bucket rate limiting.

* Per-client buckets.

* Mutex-protected concurrent access.

* Background cleanup.

* Rate-limit response headers.

* Global rate-limit configuration.

* Optional route-specific limiters.

Current defaults include:

| Configuration              | Existing default |
| -------------------------- | ---------------- |
| Requests per second        | 100              |
| Burst size                 | 200              |
| Cleanup interval           | 5 minutes        |
| Inactive bucket expiration | 15 minutes       |

These are existing defaults, not recommended universal limits.

### Critical rate-limiting findings

The active rate limiter runs before authentication and accepts identifiers derived from:

```text
X-Forwarded-For
X-Real-IP
X-User-ID
Remote address
```

Because client-supplied identity headers have not yet been removed at that point, an untrusted request may influence the identifier used for rate limiting.

Additionally:

* Route-specific overrides are loaded by configuration but are not passed to the active rate-limit middleware in `main.go`.

* The alternative route-specific limiter uses map iteration to select matching prefixes, which can produce ambiguous precedence.

* The bucket map has no explicit maximum cardinality.

* The cleanup lifecycle is not connected to graceful Gateway shutdown.

* The existing `Retry-After` calculation does not accurately represent every bucket's next available token.

The expanded design shall establish separate pre-authentication and authenticated admission controls.

### 15\. Verified resilience configuration

The existing retry configuration includes:

| Setting            | Current default  |
| ------------------ | ---------------- |
| Maximum retries    | 3                |
| Initial interval   | 100 milliseconds |
| Maximum interval   | 2 seconds        |
| Backoff multiplier | 1.5              |

The existing circuit breaker includes a failure-ratio threshold of 60%, evaluated when the request count exceeds three.

Both `retry.go` and `circuit_breaker.go` contain alternative middleware implementations that are no longer directly used by `main.go`.

These overlapping implementations should be reconciled into one authoritative Gateway resilience subsystem.

### PART II — Institutional purpose

### 16\. What the Go Gateway shall become

The Vimbai Go Gateway shall become a secure, scalable, resource-aware, resilient and deployment-independent network ingress infrastructure component.

It shall provide a controlled communication boundary between Vimbai clients, independent deployments, external systems and authoritative Vimbai services.

It shall support Vimbai operating across:

* Individuals and households.

* Small and large enterprises.

* Financial institutions.

* Governments and municipalities.

* International organisations.

* Community organisations.

* Self-hosted installations.

* Distributed and federated deployments.

* Private organisational networks.

* Low-resource environments.

* Large-scale infrastructure.

The Gateway must remain operationally independent of any particular cloud provider.

A failure affecting one organisation, Book, upstream dependency or deployment must not unnecessarily bring down unrelated Vimbai operations.

### 17\. Fundamental objectives

| Objective             | Required capability                                 |
| --------------------- | --------------------------------------------------- |
| Security              | Zero-trust ingress enforcement                      |
| Scalability           | Horizontal and vertical scaling                     |
| Resilience            | Failure isolation and controlled recovery           |
| Concurrency           | Safe concurrent request processing                  |
| Performance           | Efficient network communication                     |
| Portability           | Independent deployment                              |
| Extensibility         | Catalogue-driven route expansion                    |
| Interoperability      | Approved communication protocols                    |
| Sovereignty           | Self-hosted and federated operation                 |
| Privacy               | Minimal information exposure                        |
| Financial correctness | Preservation of authoritative operation outcomes    |
| Offline compatibility | Reliable reconnection and synchronisation transport |
| Maintainability       | Explicit subsystem boundaries                       |
| Observability         | Verifiable operational evidence                     |
| Resource awareness    | Configurable operational budgets                    |

### PART III — Architectural boundaries

### 18\. Go Gateway versus Rust Gateway

Vimbai shall not maintain two independent implementations of its business-operation authority.

Mobile

Desktop

Web

External systems

Federated systems

SDKs

### GO GATEWAY

Network ingress and reverse proxy

TLS

Routing

Admission

Streaming

Rate limiting

Resilience

Load balancing

Connections

Traffic isolation

Rust API Server and Gateway Adapter

Authoritative operation dispatch and enforcement

Wire

Security

Application

Runtime

Domain crates

Ledger Core

Ledger Services

Database

### 19\. Authoritative ownership matrix

| Component         | Responsibility                                                               |
| ----------------- | ---------------------------------------------------------------------------- |
| gateway/go/       | External network ingress, routing, transport protection and proxy resilience |
| Rust Gateway      | Authoritative operation dispatch and enforcement integration                 |
| Wire              | Canonical serialization, DTOs and representation validation                  |
| Common            | Universal types and primitives                                               |
| Application       | Business-operation orchestration                                             |
| Runtime           | Workload execution and distributed coordination                              |
| Security          | Authoritative security policies and decisions                                |
| Platform Identity | Authentication and identity evidence                                         |
| Domain Identity   | Legal and economic identity                                                  |
| RBAC              | Role-based authorisation                                                     |
| ABAC              | Attribute-based authorisation                                                |
| Tenancy           | Organisation and Book access                                                 |
| Books             | Book identity, lifecycle and container semantics                             |
| Documents         | Document lifecycle and representation semantics                              |
| Ledger Core       | Financial commitment correctness                                             |
| Ledger Services   | Ledger-derived services                                                      |
| Database          | Persistence and transactional guarantees                                     |
| Offline Sync      | Replication and reconciliation                                               |
| Events            | Authoritative event publication                                              |
| Webhooks          | External event delivery                                                      |
| Integrations      | External provider connectivity                                               |
| Monetization      | Commercial entitlement decisions                                             |
| Admin             | Administrative control-plane operations                                      |

### 20\. Prohibited responsibilities

The Go Gateway MUST NOT implement:

```text
Financial calculations
Monetary arithmetic
Accounting recognition
Double-entry validation
Ledger posting
Ledger hash chains
Financial statement generation
Tax calculations
Actuarial calculations
Inventory valuation
Payment settlement
Custody of user funds
Business workflows
Book ownership management
Document lifecycle
OCR and multimodal interpretation
Identity issuance
Password management
MFA verification algorithms
RBAC policy evaluation engines
ABAC policy evaluation engines
Independent security policies
Database transaction management
Distributed financial consensus
Replication conflict resolution
Authoritative domain event generation
Commercial subscription decisions
```

The Gateway may enforce the results of authoritative decisions, but it must not independently redefine them.

### PART IV — Complete root architecture

### 21\. Expanded directory structure

```text
gateway/go/
├── AGENTS.md
├── DESIGN.md
├── GATEWAY-CONTRACT.md
├── README.md
├── CHANGELOG.md
├── go.mod
├── go.sum
├── .dockerignore
│
├── main.go
├── main_test.go
├── events.go
│
├── config/
├── middleware/
├── utils/
│
├── internal/
├── contracts/
├── specifications/
├── profiles/
├── docs/
├── tests/
├── testdata/
├── benchmarks/
├── examples/
└── tools/
```

### 22\. Existing file migration

| Existing file                 | Target responsibility                                       |
| ----------------------------- | ----------------------------------------------------------- |
| DESIGN.md                     | Expanded master design                                      |
| README.md                     | Accurate operational and development instructions           |
| main.go                       | Composition root and startup                                |
| events.go                     | Transitional compatibility; retire inferred business events |
| config/config.go              | Configuration facade                                        |
| config/services.json          | Shared generated route catalogue                            |
| middleware/auth.go            | Authentication enforcement facade                           |
| middleware/book_context.go    | Authoritative Book context integration                      |
| middleware/ratelimit.go       | Admission-control facade                                    |
| middleware/retry.go           | Unified retry subsystem integration                         |
| middleware/circuit_breaker.go | Unified circuit-breaker integration                         |
| utils/jwt.go                  | Approved token-validation compatibility interface           |

Existing tests shall be preserved and expanded.

### PART V — Internal package architecture

### 23\. Complete internal package hierarchy

```text
internal/
├── foundation/
├── bootstrap/
├── lifecycle/
├── server/
├── listeners/
├── catalogue/
├── routing/
├── discovery/
├── upstream/
├── proxy/
├── transport/
├── protocols/
├── request/
├── response/
├── headers/
├── context/
├── authentication/
├── authorization/
├── identitybinding/
├── securitybinding/
├── tenancybinding/
├── bookbinding/
├── admission/
├── ratelimit/
├── quotas/
├── traffic/
├── loadbalancing/
├── resilience/
├── concurrency/
├── streaming/
├── transfers/
├── idempotencybinding/
├── wirebinding/
├── documentbinding/
├── containerbinding/
├── multimodalbinding/
├── eventbinding/
├── realtime/
├── syncbinding/
├── federation/
├── privacy/
├── cachebinding/
├── configuration/
├── resources/
├── health/
├── observability/
├── auditbinding/
├── administration/
├── diagnostics/
├── recovery/
├── compatibility/
└── errors/
```

Go packages shall follow normal Go conventions. Unlike Rust, directories do not require `mod.rs` files.

Packages shall be introduced only where they establish meaningful responsibility boundaries.

### PART VI — Foundation

### 24\. Gateway foundations

```text
internal/foundation/
├── gateway.go
├── instance.go
├── deployment.go
├── service_reference.go
├── route_reference.go
├── operation_reference.go
├── request_reference.go
├── configuration_revision.go
├── clock.go
├── interfaces.go
└── invariants.go
```

This package shall define Gateway-local infrastructure contracts.

Universal financial and business types must not be recreated in Go.

Cross-language references shall follow the authoritative published contracts.

### PART VII — Bootstrap and lifecycle

### 25\. Gateway startup

```text
internal/bootstrap/
├── bootstrap.go
├── dependency_graph.go
├── configuration_loader.go
├── catalogue_loader.go
├── contract_loader.go
├── dependency_validation.go
├── security_validation.go
├── component_initialization.go
├── middleware_registration.go
├── route_registration.go
├── startup_verification.go
└── startup_error.go
```

### 26\. Gateway lifecycle

```text
internal/lifecycle/
├── lifecycle.go
├── state.go
├── startup.go
├── readiness.go
├── running.go
├── draining.go
├── shutdown.go
├── signal_handler.go
├── component_closer.go
├── shutdown_deadline.go
└── lifecycle_test.go
```

Created

Configuration validated

Dependencies initialized

Ready

Running

Draining

Stopped

Graceful shutdown shall:

* Stop admitting new requests.

* Allow eligible in-flight requests to finish.

* Drain active streams according to policy.

* Cancel expired workloads.

* Close upstream connections.

* Stop cleanup goroutines.

* Flush permitted operational evidence.

* Release resources.

The Gateway must not report an interrupted financial operation as rolled back unless the authoritative engine confirms that outcome.

### PART VIII — Server infrastructure

### 27\. Managed server

```text
internal/server/
├── server.go
├── echo_binding.go
├── http_server.go
├── server_configuration.go
├── middleware_chain.go
├── handler_registry.go
├── error_handler.go
├── connection_tracking.go
├── request_tracking.go
├── timeout_configuration.go
└── graceful_shutdown.go
```

### 28\. Network listeners

```text
internal/listeners/
├── listener.go
├── listener_registry.go
├── listener_configuration.go
│
├── tcp/
│   ├── listener.go
│   ├── socket_configuration.go
│   └── connection_limits.go
│
├── tls/
│   ├── listener.go
│   ├── certificate_binding.go
│   ├── certificate_reload.go
│   ├── protocol_policy.go
│   └── mutual_tls.go
│
├── local/
│   ├── loopback_listener.go
│   └── unix_socket_binding.go
│
└── verification/
    ├── listener_test.go
    └── tls_test.go
```

Public, private, administrative and internal listeners should be separable.

Administrative operations must not automatically become public merely because they exist in the service catalogue.

### PART IX — Service catalogue

### 29\. Authoritative catalogue consumption

```text
internal/catalogue/
├── catalogue.go
├── catalogue_loader.go
├── catalogue_descriptor.go
├── catalogue_revision.go
├── service_descriptor.go
├── operation_descriptor.go
├── route_descriptor.go
├── capability_descriptor.go
│
├── validation/
│   ├── schema_validation.go
│   ├── duplicate_validation.go
│   ├── route_conflict_validation.go
│   ├── target_validation.go
│   ├── security_validation.go
│   └── compatibility_validation.go
│
├── snapshots/
│   ├── snapshot.go
│   ├── snapshot_builder.go
│   ├── snapshot_activation.go
│   └── snapshot_rollback.go
│
└── verification/
    ├── catalogue_conformance_test.go
    └── engine_address_test.go
```

### 30\. Single source of truth

The existing:

```text
gateway/go/config/services.json
```

shall remain a consumer-facing catalogue artifact, reconciled with the authoritative generated service catalogue.

The Gateway shall not maintain a competing manually written inventory of financial services.

Every exposed operation should declare its applicable:

| Metadata                        | Purpose                            |
| ------------------------------- | ---------------------------------- |
| Service identity                | Authoritative service reference    |
| Operation identity              | Exact operation being requested    |
| Path                            | Published address                  |
| HTTP method                     | Permitted request method           |
| Version                         | Contract revision                  |
| Authentication policy reference | Required identity evidence         |
| Authorisation reference         | Applicable access requirements     |
| Book scope requirement          | Required contextual scope          |
| Request schema reference        | Wire representation                |
| Response schema reference       | Wire representation                |
| Streaming capability            | Supported transfer behaviour       |
| Retry classification            | Whether replay is permitted        |
| Idempotency requirement         | Authoritative operation identity   |
| Resource profile                | Admission budgets                  |
| Upstream reference              | Deployment-independent destination |

These are proposed catalogue extensions, not fields currently verified in `services.json`.

### PART X — Routing

### 31\. Routing infrastructure

```text
internal/routing/
├── router.go
├── route.go
├── route_table.go
├── route_snapshot.go
├── route_resolution.go
├── route_registration.go
├── route_precedence.go
│
├── matching/
│   ├── exact_match.go
│   ├── segment_match.go
│   ├── prefix_match.go
│   ├── parameter_match.go
│   ├── method_match.go
│   └── host_match.go
│
├── paths/
│   ├── path_validation.go
│   ├── path_normalization.go
│   ├── escaped_path.go
│   ├── prefix_transformation.go
│   ├── query_preservation.go
│   └── traversal_protection.go
│
├── versioning/
│   ├── version_resolution.go
│   ├── version_alias.go
│   ├── version_negotiation.go
│   └── deprecation.go
│
└── verification/
    ├── route_matching_test.go
    ├── path_security_test.go
    └── version_routing_test.go
```

### 32\. Routing invariants

The same resolved operation must govern authentication, authorisation, rate limiting, retry eligibility and upstream forwarding.

For example, `/identity` must not automatically match `/identity-unrelated`.

Version aliases must resolve consistently before authentication is evaluated.

Path transformations must preserve legitimate encoded identifiers without allowing path ambiguity or traversal.

The Gateway shall reject ambiguous route definitions during catalogue activation.

### PART XI — Service discovery

### 33\. Deployment-independent discovery

```text
internal/discovery/
├── discovery.go
├── resolver.go
├── endpoint.go
├── endpoint_set.go
├── discovery_snapshot.go
│
├── static/
│   ├── static_resolver.go
│   └── configuration_binding.go
│
├── dns/
│   ├── dns_resolver.go
│   ├── dns_refresh.go
│   └── address_validation.go
│
├── orchestration/
│   ├── provider_contract.go
│   ├── container_binding.go
│   └── kubernetes_binding.go
│
└── verification/
    ├── discovery_test.go
    └── endpoint_change_test.go
```

The Gateway shall support approved deployment mechanisms without requiring Kubernetes.

Discovery must distinguish:

* Service identity.

* Service instance.

* Network address.

* Deployment.

* Failure domain.

* Supported contract revision.

### PART XII — Upstream management

### 34\. Upstream infrastructure

```text
internal/upstream/
├── upstream.go
├── upstream_registry.go
├── upstream_group.go
├── upstream_instance.go
├── upstream_capabilities.go
├── upstream_health.go
├── upstream_selection.go
├── upstream_configuration.go
├── upstream_lifecycle.go
├── upstream_isolation.go
└── upstream_test.go
```

The Gateway shall not assume that every route targeting the same URL has identical operational characteristics.

An expensive report-generation endpoint should not unnecessarily exhaust the resources available to ordinary transaction requests.

### PART XIII — Reverse proxy

### 35\. Proxy architecture

```text
internal/proxy/
├── proxy.go
├── proxy_factory.go
├── proxy_handler.go
├── reverse_proxy_binding.go
├── proxy_context.go
├── upstream_request.go
├── upstream_response.go
│
├── forwarding/
│   ├── request_forwarding.go
│   ├── response_forwarding.go
│   ├── header_forwarding.go
│   ├── body_forwarding.go
│   ├── trailer_forwarding.go
│   └── cancellation_forwarding.go
│
├── buffering/
│   ├── buffer_policy.go
│   ├── bounded_buffer.go
│   ├── replayable_body.go
│   └── response_commitment.go
│
├── failures/
│   ├── transport_failure.go
│   ├── upstream_failure.go
│   ├── partial_response.go
│   └── uncertain_outcome.go
│
└── verification/
    ├── proxy_test.go
    ├── cancellation_test.go
    └── streaming_proxy_test.go
```

The existing standard-library `httputil.ReverseProxy` shall remain the preferred foundation where suitable.

A proprietary HTTP proxy implementation is unnecessary.

### PART XIV — Transport infrastructure

### 36\. Connection management

```text
internal/transport/
├── transport.go
├── transport_registry.go
├── transport_factory.go
├── transport_configuration.go
│
├── connections/
│   ├── connection_pool.go
│   ├── pool_registry.go
│   ├── connection_reuse.go
│   ├── idle_connection.go
│   ├── connection_budget.go
│   └── pool_shutdown.go
│
├── timeouts/
│   ├── dial_timeout.go
│   ├── handshake_timeout.go
│   ├── header_timeout.go
│   ├── idle_timeout.go
│   ├── request_deadline.go
│   └── stream_deadline.go
│
├── tls/
│   ├── client_configuration.go
│   ├── trust_store_binding.go
│   ├── certificate_validation.go
│   ├── certificate_rotation.go
│   └── service_identity_binding.go
│
└── verification/
    ├── connection_pool_test.go
    └── transport_failure_test.go
```

Transport pools shall be reused across compatible routes.

Pool boundaries shall account for upstream identity, trust configuration, protocol and isolation requirements.

### PART XV — Protocol support

### 37\. Extensible communication protocols

```text
internal/protocols/
├── protocol.go
├── protocol_registry.go
├── protocol_capabilities.go
│
├── http/
│   ├── http_binding.go
│   ├── http1_binding.go
│   └── http2_binding.go
│
├── websocket/
│   ├── upgrade.go
│   ├── connection.go
│   ├── forwarding.go
│   └── lifecycle.go
│
├── sse/
│   ├── stream.go
│   ├── forwarding.go
│   └── reconnection_binding.go
│
├── grpc/
│   ├── protocol_binding.go
│   ├── metadata_binding.go
│   └── stream_binding.go
│
└── extensions/
    ├── protocol_contract.go
    └── protocol_registration.go
```

| Protocol           | Intended capability                   |
| ------------------ | ------------------------------------- |
| HTTP/1.1           | Existing HTTP compatibility           |
| HTTP/2             | Multiplexed communication             |
| HTTP/3             | Candidate future transport            |
| WebSocket          | Bidirectional real-time communication |
| Server-Sent Events | Continuous server updates             |
| gRPC               | Candidate typed service communication |

Only HTTP proxying is established by the inspected implementation. Other protocol support requires implementation and conformance evidence.

Wire shall remain responsible for payload representation.

### PART XVI — Request and response processing

### 38\. Request infrastructure

```text
internal/request/
├── request.go
├── request_identity.go
├── request_context.go
├── request_metadata.go
├── request_classification.go
├── request_validation.go
├── request_deadline.go
├── request_cancellation.go
├── body_policy.go
├── content_type.go
└── request_test.go
```

### 39\. Response infrastructure

```text
internal/response/
├── response.go
├── response_metadata.go
├── response_status.go
├── response_headers.go
├── response_commitment.go
├── response_stream.go
├── response_trailers.go
├── partial_response.go
├── upstream_error_binding.go
└── response_test.go
```

The Gateway shall preserve authoritative upstream response semantics.

It must not convert an upstream pending operation into a completed operation, or convert an uncertain financial outcome into a definitive failure.

### PART XVII — Header security

### 40\. Trusted header infrastructure

```text
internal/headers/
├── header_policy.go
├── header_registry.go
├── header_validation.go
├── header_sanitization.go
│
├── identity/
│   ├── identity_headers.go
│   ├── identity_header_removal.go
│   └── trusted_identity_injection.go
│
├── tenancy/
│   ├── organisation_headers.go
│   ├── book_headers.go
│   └── trusted_scope_injection.go
│
├── forwarding/
│   ├── forwarded_headers.go
│   ├── trusted_proxy_chain.go
│   ├── client_address.go
│   └── hop_by_hop_headers.go
│
├── security/
│   ├── security_headers.go
│   ├── cors_headers.go
│   └── credential_forwarding.go
│
└── verification/
    ├── header_spoofing_test.go
    └── trusted_proxy_test.go
```

### 41\. Header ownership

| Header category          | Trust treatment                      |
| ------------------------ | ------------------------------------ |
| Client-requested Book ID | Untrusted requested scope            |
| User identity headers    | Strip and reconstruct                |
| Book role and tier       | Authoritative evidence only          |
| Organisation authority   | Authoritative evidence only          |
| Forwarded client address | Trusted proxy chain only             |
| Correlation ID           | Validate or regenerate               |
| Idempotency key          | Preserve and validate representation |
| Authorization            | Forward only to approved recipients  |

An internal HTTP header is not intrinsically trustworthy.

Downstream services must authenticate the Gateway or independently validate the applicable authority evidence.

### PART XVIII — Authentication

### 42\. Authentication infrastructure

```text
internal/authentication/
├── authentication.go
├── authentication_context.go
├── authentication_result.go
├── authentication_policy_binding.go
│
├── bearer/
│   ├── bearer_extraction.go
│   ├── bearer_validation.go
│   └── bearer_errors.go
│
├── jwt/
│   ├── token_validation.go
│   ├── token_profile.go
│   ├── claims_binding.go
│   ├── algorithm_policy.go
│   ├── issuer_validation.go
│   ├── audience_validation.go
│   ├── temporal_validation.go
│   ├── token_purpose_validation.go
│   └── legacy_claims_binding.go
│
├── keys/
│   ├── verification_key_binding.go
│   ├── key_resolution.go
│   ├── key_rotation.go
│   └── key_cache_binding.go
│
├── service/
│   ├── service_authentication.go
│   ├── workload_identity_binding.go
│   └── mutual_tls_binding.go
│
└── verification/
    ├── authentication_test.go
    ├── token_profile_test.go
    ├── key_rotation_test.go
    └── invalid_token_test.go
```

Platform Identity shall own credential issuance, account authentication, session management, MFA and identity evidence.

The Go Gateway shall validate applicable credentials according to the approved identity and security contracts.

### PART XIX — Authorisation

### 43\. Authoritative decision enforcement

```text
internal/authorization/
├── authorization.go
├── authorization_request.go
├── authorization_context.go
├── decision_binding.go
├── decision_validation.go
├── decision_enforcement.go
├── obligation_binding.go
├── approval_binding.go
├── step_up_binding.go
├── unavailable_authority.go
└── authorization_test.go
```

The Gateway shall support authoritative outcomes such as:

| Decision          | Gateway behaviour                             |
| ----------------- | --------------------------------------------- |
| Permit            | Continue subject to required obligations      |
| Deny              | Reject                                        |
| Approval required | Preserve approval-required outcome            |
| Step-up required  | Return approved authentication challenge      |
| Indeterminate     | Do not grant protected access                 |
| Not applicable    | Follow the authoritative composition contract |

A second RBAC or ABAC evaluation engine shall not be implemented in Go.

### PART XX — Security integration

### 44\. Zero-trust enforcement

```text
internal/securitybinding/
├── security_contract.go
├── security_context.go
├── authority_evidence.go
├── security_decision.go
├── policy_revision.go
│
├── enforcement/
│   ├── request_enforcement.go
│   ├── response_enforcement.go
│   ├── connection_enforcement.go
│   └── obligation_enforcement.go
│
├── network/
│   ├── trusted_network_binding.go
│   ├── destination_policy.go
│   ├── proxy_policy.go
│   ├── ssrf_protection.go
│   └── redirect_policy.go
│
├── revocation/
│   ├── revocation_binding.go
│   ├── evidence_invalidation.go
│   └── connection_revocation.go
│
└── verification/
    ├── security_enforcement_test.go
    └── zero_trust_test.go
```

The previously discussed expanded `domains/security/` implementation shall remain authoritative.

The Go Gateway must consume its approved contracts through an appropriate service or language-independent interface.

It shall not recreate the Security crate in Go.

### 45\. Network security requirements

The Gateway must protect against:

* Header spoofing.

* Request smuggling.

* Ambiguous request framing.

* Path traversal.

* Unauthorised upstream destinations.

* Server-side request forgery.

* Malicious redirects.

* Untrusted forwarded addresses.

* Credential leakage.

* Excessive connection creation.

* Slow-request exhaustion.

* Unauthorised protocol upgrades.

* Cross-organisation information disclosure.

### PART XXI — Identity integration

### 46\. Platform and domain identity

```text
internal/identitybinding/
├── identity_contract.go
├── authenticated_subject.go
├── identity_evidence.go
├── session_reference.go
├── device_reference.go
├── service_reference.go
├── workload_reference.go
├── identity_provider_reference.go
├── identity_revocation.go
└── identity_binding_test.go
```

Authentication identity and economic identity must remain distinct.

A supplier, customer or other counterparty represented in a financial Book does not necessarily require a Gateway login account.

The Gateway shall not implement KYC, KYB, beneficial ownership verification or counterparty resolution.

### PART XXII — Tenancy

### 47\. Organisation isolation

```text
internal/tenancybinding/
├── tenancy_contract.go
├── organisation_reference.go
├── requested_scope.go
├── verified_scope.go
├── organisation_access_binding.go
├── tenant_isolation.go
├── cross_tenant_protection.go
├── tenancy_evidence.go
└── tenancy_binding_test.go
```

The Gateway shall preserve the authoritative distinction between:

* User identity.

* Organisation identity.

* Book identity.

* Deployment identity.

* Service identity.

It must not infer that access to one organisation grants access to another organisation.

### PART XXIII — Books

### 48\. Universal Book context

```text
internal/bookbinding/
├── book_contract.go
├── book_reference.go
├── book_context.go
├── requested_book_scope.go
├── verified_book_scope.go
├── book_access_binding.go
├── book_role_binding.go
├── book_capability_binding.go
├── book_evidence.go
│
├── cache/
│   ├── evidence_cache.go
│   ├── cache_key.go
│   ├── cache_expiration.go
│   ├── cache_invalidation.go
│   └── cache_budget.go
│
└── verification/
    ├── book_context_test.go
    ├── book_revocation_test.go
    └── cross_book_isolation_test.go
```

### 49\. Supported Book types

The Gateway shall accommodate every approved Book type without requiring a new Gateway implementation.

```text
Personal
Household
Family
Community
Sole Trader
Partnership
Company
Cooperative
Nonprofit
Charity
Foundation
Trust
Estate
Government
Municipality
Financial Institution
International Organisation
Custom Book types
```

These are the previously discussed target Book definitions.

The Gateway shall not hardcode their accounting, organisational or commercial rules.

### 50\. Book access processing

Client requests Book scopeUntrusted Book reference

Authenticated identity establishedPlatform Identity evidence

Authoritative access resolutionTenancy, Books and Security

Verified context constructedGateway enforcement

Operation forwardedAuthoritative downstream revalidation

Book membership alone does not establish permission to execute every operation inside that Book.

### PART XXIV — Admission control

### 51\. Request admission

```text
internal/admission/
├── admission.go
├── admission_context.go
├── admission_decision.go
├── admission_policy_binding.go
│
├── unauthenticated/
│   ├── connection_admission.go
│   ├── address_admission.go
│   └── authentication_request_budget.go
│
├── authenticated/
│   ├── subject_admission.go
│   ├── organisation_admission.go
│   ├── book_admission.go
│   └── operation_admission.go
│
├── workload/
│   ├── workload_classification.go
│   ├── request_cost.go
│   ├── concurrency_admission.go
│   └── overload_admission.go
│
└── verification/
    ├── admission_test.go
    └── overload_test.go
```

Admission control determines whether infrastructure resources are available to accept a request.

It is distinct from business authorisation.

### PART XXV — Rate limiting

### 52\. Expanded rate-limiting infrastructure

```text
internal/ratelimit/
├── limiter.go
├── limiter_registry.go
├── limiter_configuration.go
├── limit_context.go
├── limit_decision.go
│
├── algorithms/
│   ├── token_bucket.go
│   ├── algorithm_contract.go
│   └── algorithm_verification.go
│
├── dimensions/
│   ├── address_limit.go
│   ├── subject_limit.go
│   ├── organisation_limit.go
│   ├── book_limit.go
│   ├── route_limit.go
│   ├── service_limit.go
│   └── deployment_limit.go
│
├── state/
│   ├── bucket_registry.go
│   ├── bucket_key.go
│   ├── bucket_expiration.go
│   ├── bucket_cleanup.go
│   └── cardinality_budget.go
│
├── distributed/
│   ├── coordinator_contract.go
│   ├── local_allowance.go
│   └── unavailable_coordinator.go
│
└── verification/
    ├── token_bucket_test.go
    ├── concurrent_limit_test.go
    └── rate_limit_isolation_test.go
```

The existing token-bucket algorithm should be strengthened rather than duplicated.

Distributed rate limiting must explicitly distinguish instance-local limits from deployment-wide limits.

A local in-memory limiter must not be advertised as a globally coordinated limit.

### PART XXVI — Resource quotas

### 53\. Operational quotas

```text
internal/quotas/
├── quota.go
├── quota_reference.go
├── quota_policy_binding.go
├── quota_context.go
├── quota_usage.go
├── quota_admission.go
├── connection_quota.go
├── stream_quota.go
├── transfer_quota.go
├── concurrency_quota.go
└── quota_test.go
```

Infrastructure quotas shall remain separate from commercial subscription entitlements.

Monetization and Admin establish their respective authoritative policies.

The Gateway enforces approved infrastructure restrictions.

### PART XXVII — Traffic management

### 54\. Traffic infrastructure

```text
internal/traffic/
├── traffic.go
├── traffic_class.go
├── traffic_policy.go
├── traffic_context.go
│
├── prioritization/
│   ├── priority_binding.go
│   ├── priority_queue.go
│   └── fairness.go
│
├── shaping/
│   ├── bandwidth_policy.go
│   ├── bandwidth_limiter.go
│   └── transfer_shaping.go
│
├── overload/
│   ├── overload_detection.go
│   ├── load_shedding.go
│   ├── admission_reduction.go
│   └── recovery_threshold.go
│
└── verification/
    ├── fairness_test.go
    └── traffic_isolation_test.go
```

Traffic prioritisation shall not alter the authoritative financial ordering of operations.

A high-priority network request does not automatically receive permission to bypass accounting or ledger requirements.

### PART XXVIII — Load balancing

### 55\. Upstream selection

```text
internal/loadbalancing/
├── load_balancer.go
├── balancing_policy.go
├── endpoint_selection.go
├── endpoint_eligibility.go
│
├── strategies/
│   ├── round_robin.go
│   ├── weighted_selection.go
│   ├── least_connections.go
│   └── strategy_contract.go
│
├── affinity/
│   ├── affinity_policy.go
│   ├── session_affinity.go
│   └── stream_affinity.go
│
├── health/
│   ├── endpoint_health_binding.go
│   └── unhealthy_endpoint_exclusion.go
│
└── verification/
    ├── balancing_test.go
    └── failover_test.go
```

These strategies are proposed capabilities.

Financial writes may only be routed to authoritative destinations permitted to process the relevant Book and operation.

The Gateway shall not independently select an arbitrary financial replica for writes.

### PART XXIX — Resilience

### 56\. Unified resilience infrastructure

```text
internal/resilience/
├── resilience.go
├── resilience_policy.go
├── failure_classification.go
├── operation_outcome.go
│
├── retry/
│   ├── retry_policy.go
│   ├── retry_eligibility.go
│   ├── retry_executor.go
│   ├── backoff_binding.go
│   ├── jitter.go
│   ├── retry_budget.go
│   ├── retry_deadline.go
│   └── retry_cancellation.go
│
├── circuitbreaker/
│   ├── breaker.go
│   ├── breaker_registry.go
│   ├── breaker_policy.go
│   ├── failure_accounting.go
│   ├── half_open.go
│   └── breaker_binding.go
│
├── bulkheads/
│   ├── bulkhead.go
│   ├── isolation_group.go
│   ├── concurrency_budget.go
│   └── queue_budget.go
│
├── failover/
│   ├── failover_policy.go
│   ├── eligible_destination.go
│   ├── failover_execution.go
│   └── failover_restrictions.go
│
├── uncertainty/
│   ├── uncertain_outcome.go
│   ├── reconciliation_binding.go
│   └── operation_status_binding.go
│
└── verification/
    ├── retry_test.go
    ├── breaker_test.go
    ├── bulkhead_test.go
    └── uncertain_commit_test.go
```

### 57\. Retry policy

| Operation                                         | Default proposed behaviour   |
| ------------------------------------------------- | ---------------------------- |
| Explicitly replay-safe read                       | Eligible for bounded retry   |
| Financial write without authoritative idempotency | No automatic replay          |
| Financial write with durable idempotency          | Conditional replay           |
| Document upload                                   | Approved resumable transfer  |
| Streaming response already started                | No transparent restart       |
| Authentication failure                            | No automatic replay          |
| Permission denied                                 | No retry                     |
| Rate-limit response                               | Follow approved retry policy |
| Unknown commitment outcome                        | Reconcile original operation |
| Invalid request                                   | No retry                     |

The existing retry middleware and retry implementation in `main.go` shall be reconciled into this subsystem.

### 58\. Circuit-breaker isolation

Go Gateway

Accounting

Closed circuit

Document processing

Open circuit

Reporting

Closed circuit

Illustrative logical isolation. Actual independence depends on upstream deployment and shared dependencies.

Circuit breakers shall reflect actual dependency and failure boundaries.

The Gateway cannot guarantee isolation between services sharing an exhausted database or process merely by assigning separate circuit breakers.

### PART XXX — Concurrency

### 59\. Concurrent request processing

```text
internal/concurrency/
├── concurrency.go
├── request_group.go
├── connection_group.go
├── concurrency_budget.go
├── semaphore.go
├── bounded_queue.go
├── worker_group.go
├── cancellation_group.go
├── configuration_snapshot.go
├── goroutine_lifecycle.go
├── resource_release.go
└── concurrency_test.go
```

Mandatory concurrency requirements:

* No unbounded background goroutine creation.

* No uncontrolled queue growth.

* No cross-request mutable-state leakage.

* No unsafe concurrent map access.

* Cancellation propagation.

* Bounded concurrent upstream requests.

* Consistent configuration snapshots.

* Graceful component termination.

* Race-detector verification.

Runtime shall remain responsible for authoritative business workload scheduling.

### PART XXXI — Streaming

### 60\. Universal streaming infrastructure

```text
internal/streaming/
├── stream.go
├── stream_context.go
├── stream_registry.go
├── stream_lifecycle.go
├── stream_policy.go
│
├── inbound/
│   ├── request_stream.go
│   ├── upload_stream.go
│   ├── bounded_reader.go
│   └── stream_validation_binding.go
│
├── outbound/
│   ├── response_stream.go
│   ├── download_stream.go
│   ├── bounded_writer.go
│   └── flush_binding.go
│
├── bidirectional/
│   ├── duplex_stream.go
│   ├── stream_forwarding.go
│   └── stream_cancellation.go
│
├── backpressure/
│   ├── flow_control.go
│   ├── buffer_budget.go
│   ├── slow_consumer.go
│   └── producer_coordination.go
│
└── verification/
    ├── large_stream_test.go
    ├── bounded_memory_test.go
    ├── slow_consumer_test.go
    └── interrupted_stream_test.go
```

### 61\. Streaming architecture

Client upload or download

Incremental forwarding through bounded buffers

Authoritative upstream service

The Gateway should not require an entire large Book or document to fit into memory before forwarding begins.

### PART XXXII — Large transfers

### 62\. Resumable transfer infrastructure

```text
internal/transfers/
├── transfer.go
├── transfer_reference.go
├── transfer_context.go
├── transfer_policy.go
│
├── uploads/
│   ├── upload_admission.go
│   ├── upload_forwarding.go
│   ├── multipart_binding.go
│   └── resumable_upload_binding.go
│
├── downloads/
│   ├── download_forwarding.go
│   ├── range_request.go
│   ├── range_response.go
│   └── resumable_download_binding.go
│
├── integrity/
│   ├── integrity_metadata_binding.go
│   ├── content_length_validation.go
│   └── completion_binding.go
│
└── verification/
    ├── resumable_transfer_test.go
    └── interrupted_transfer_test.go
```

The authoritative document, Book or storage service owns durable transfer sessions and completion semantics.

The Gateway provides controlled network transfer.

### PART XXXIII — Encrypted Books

### 63\. Encrypted container transport

```text
internal/containerbinding/
├── container_contract.go
├── container_type_reference.go
├── container_upload.go
├── container_download.go
├── encrypted_stream.go
├── container_range_binding.go
├── container_integrity_binding.go
├── container_transfer_context.go
└── container_transport_test.go
```

All previously discussed encrypted Vimbai formats shall be transportable.

| Proposed format | Gateway responsibility              |
| --------------- | ----------------------------------- |
| .vbook          | Secure complete Book transfer       |
| .vbooks         | Secure Book collection transfer     |
| .vbackup        | Backup package transfer             |
| .vdelta         | Incremental change-package transfer |
| .vdoc           | Protected document transfer         |
| .vtemplate      | Template package transfer           |

The Gateway shall not decrypt an end-to-end encrypted Book merely to forward it.

It must not require access to the Book's financial contents, encryption keys or private document information.

Books and Security remain authoritative for the container format and cryptographic protection.

### PART XXXIV — Universal documents

### 64\. Document transport

```text
internal/documentbinding/
├── document_contract.go
├── document_reference.go
├── document_upload.go
├── document_download.go
├── document_stream.go
├── attachment_transfer.go
├── document_metadata_binding.go
├── document_verification_binding.go
├── document_range_binding.go
└── document_transport_test.go
```

### 65\. Complete document coverage

The Gateway shall accommodate all previously discussed document families.

| Family                      | Representative documents                                   |
| --------------------------- | ---------------------------------------------------------- |
| Sales and commercial        | Quotations, sales orders, invoices, credit notes, receipts |
| Procurement                 | Requisitions, RFQs, purchase orders, supplier quotations   |
| Accounting and financial    | Journals, vouchers, trial balances, financial statements   |
| Inventory and warehouse     | GRNs, stock cards, stocktake sheets, transfer notes        |
| Human resources and payroll | Employment contracts, payslips, timesheets                 |
| Legal and contracts         | Agreements, leases, legal evidence                         |
| Governance                  | Constitutions, resolutions, minutes, registers             |
| Tax and statutory           | Tax returns, assessments, statutory declarations           |
| Banking and treasury        | Bank statements, reconciliations, payment confirmations    |
| Assets and property         | Asset registers, valuations, disposal records              |
| Budgeting and planning      | Budgets, forecasts, financial scenarios                    |
| Manufacturing               | Bills of materials, production orders, quality records     |
| Logistics and trade         | Waybills, manifests, delivery notes, customs documents     |
| Insurance and actuarial     | Policies, claims, actuarial reports                        |
| Audit, risk and compliance  | Audit findings, evidence, regulatory submissions           |
| Projects                    | Project plans, progress reports, cost reports              |
| Government                  | Public budgets, expenditure and administrative records     |
| Nonprofit and community     | Grants, donations, membership records                      |
| Personal and household      | Receipts, bills, personal financial records                |
| General administration      | Certificates, forms, letters, correspondence               |

New document types shall not require rewriting the Gateway.

Documents and Wire define the applicable contracts.

The Gateway handles authorised transmission.

### PART XXXV — Multimodal and OCR+

### 66\. Multimodal transport

```text
internal/multimodalbinding/
├── multimodal_contract.go
├── modality_reference.go
├── ingestion_binding.go
├── extraction_result_binding.go
│
├── images/
│   ├── image_upload.go
│   └── image_stream.go
│
├── audio/
│   ├── audio_upload.go
│   └── audio_stream.go
│
├── video/
│   ├── video_upload.go
│   └── video_stream.go
│
├── documents/
│   ├── scanned_document_upload.go
│   └── extraction_stream.go
│
└── verification/
    ├── multimodal_stream_test.go
    └── multimodal_resource_test.go
```

The Gateway shall support authorised transmission of images, audio, video, scanned books and extraction results.

It must not implement:

* OCR algorithms.

* Speech recognition.

* Image recognition.

* Document interpretation.

* Accounting inference.

* Vimbai Intelligence algorithms.

These remain in their authoritative components.

### PART XXXVI — Wire integration

### 67\. Representation preservation

```text
internal/wirebinding/
├── wire_contract.go
├── representation_profile.go
├── content_type_binding.go
├── schema_reference.go
├── version_binding.go
├── canonical_payload_binding.go
├── opaque_payload.go
├── error_representation.go
├── streaming_representation.go
└── wire_conformance_test.go
```

The Gateway must preserve exact financial representations.

For example:

```json
{
  "amount": "9007199254740993.123456",
  "currency": "USD"
}
```

It must not convert this amount into Go `float64`.

The Gateway should forward opaque payload bytes wherever possible.

Where envelope inspection is required, exact numeric representation and identifier preservation must be maintained.

The existing Rust Wire package, `vimbai_bridge`, and its published contracts shall remain authoritative for Vimbai representation semantics.

### PART XXXVII — Idempotency

### 68\. Authoritative idempotency binding

```text
internal/idempotencybinding/
├── idempotency_contract.go
├── idempotency_key.go
├── operation_reference.go
├── key_validation.go
├── key_forwarding.go
├── replay_eligibility.go
├── commitment_receipt_binding.go
├── duplicate_outcome_binding.go
├── uncertain_outcome_binding.go
└── idempotency_binding_test.go
```

The Gateway shall preserve the original operation identity across approved retries.

It must not generate a new financial operation identity merely because the first network attempt failed.

The Gateway shall not implement an independent financial deduplication database.

### 69\. Financial operation outcome model

| Outcome       | Gateway interpretation                         |
| ------------- | ---------------------------------------------- |
| Not forwarded | Request was not admitted or transmitted        |
| Forwarded     | Upstream received or may have received request |
| Accepted      | Authoritative acceptance                       |
| Pending       | Operation remains incomplete                   |
| Committed     | Authoritative commitment evidence              |
| Rejected      | Authoritative rejection                        |
| Uncertain     | Outcome cannot yet be established              |
| Reconciled    | Authoritative outcome subsequently resolved    |

A network timeout alone cannot establish whether a financial transaction committed.

### PART XXXVIII — Ledger Core integration

### 70\. Financial correctness preservation

The Gateway shall support all previously discussed Ledger Core guarantees without duplicating their implementation.

| Guarantee      | Gateway contribution                       |
| -------------- | ------------------------------------------ |
| Atomicity      | Preserve operation boundaries              |
| Consistency    | Do not bypass authoritative validation     |
| Isolation      | Isolate network request contexts           |
| Durability     | Preserve authoritative commitment receipts |
| Immutability   | Do not rewrite committed information       |
| Determinism    | Preserve canonical request representation  |
| Idempotency    | Preserve operation identity                |
| Traceability   | Propagate correlation references           |
| Recoverability | Support authoritative reconciliation       |

Ledger Core and its associated persistence and application mechanisms remain responsible for the actual guarantees.

The Gateway shall not contain a `ledger_core` implementation in Go.

### PART XXXIX — Accounting and reporting

### 71\. Continuous financial reporting

The Gateway shall support users accessing financial statements and reports at any minute, hour, day or year.

It shall transport authoritative:

* Trial balances.

* Statements of financial position.

* Income statements.

* Cash-flow statements.

* Statements of changes in equity.

* Budget comparisons.

* Consolidated financial statements.

* Management reports.

* Tax reports.

* Actuarial reports.

* Regulatory reports.

Accounting and Reporting shall generate the actual results.

The Gateway shall preserve reporting timestamps, checkpoints, completeness information, applicable frameworks and provisional status.

It must not require an accounting period to be closed before forwarding an authorised report request.

### PART XL — Events

### 72\. Corrected event architecture

```text
internal/eventbinding/
├── event_contract.go
├── event_reference.go
├── event_subscription_binding.go
├── event_stream_forwarding.go
├── event_checkpoint_binding.go
├── event_acknowledgement_binding.go
├── ingress_observation.go
└── event_binding_test.go
```

The existing `events.go` shall not remain an authoritative source of business events.

Client request

Go GatewayRequest forwarding and ingress telemetry

Authoritative application operation

Durable commitment and event coordination

Platform Events

Automation

Notifications

Webhooks

Business events shall reflect actual authoritative business outcomes.

The Gateway may generate infrastructure observations such as request received, upstream unavailable or connection terminated.

These must be distinguishable from financial events.

### PART XLI — Real-time communication

### 73\. Real-time infrastructure

```text
internal/realtime/
├── realtime.go
├── connection_registry.go
├── connection_context.go
├── subscription_binding.go
├── subscription_authority.go
├── connection_lifecycle.go
│
├── websocket/
│   ├── websocket_proxy.go
│   ├── upgrade_validation.go
│   ├── connection_forwarding.go
│   └── heartbeat_binding.go
│
├── sse/
│   ├── event_stream.go
│   ├── stream_forwarding.go
│   └── cursor_binding.go
│
├── recovery/
│   ├── reconnect_binding.go
│   ├── resume_binding.go
│   └── subscription_revalidation.go
│
└── verification/
    ├── realtime_connection_test.go
    └── subscription_revocation_test.go
```

Platform Events owns subscriptions and event semantics.

The Gateway owns the network connection and transport enforcement.

### PART XLII — Offline synchronisation

### 74\. Synchronisation transport

```text
internal/syncbinding/
├── sync_contract.go
├── replica_reference.go
├── device_reference.go
├── sync_session_binding.go
├── push_forwarding.go
├── pull_forwarding.go
├── checkpoint_binding.go
├── cursor_binding.go
├── change_package_transfer.go
├── reconnect_binding.go
├── reconciliation_forwarding.go
└── sync_transport_test.go
```

Offline Sync shall remain responsible for:

```text
Replication
Causality
Change tracking
Conflict detection
Conflict resolution
Convergence
Anti-entropy
Authoritative reconciliation
```

The Go Gateway shall support efficient and resumable communication when offline devices reconnect.

It must not invent a second replication protocol or independently resolve conflicting financial records.

Vimbai's local runtime must remain capable of authorised offline operation without requiring the Go Gateway to be reachable.

### PART XLIII — Federation

### 75\. Sovereign deployment communication

```text
internal/federation/
├── federation.go
├── deployment_reference.go
├── peer_reference.go
├── peer_registry_binding.go
├── federation_context.go
│
├── trust/
│   ├── peer_identity_binding.go
│   ├── trust_evidence.go
│   ├── certificate_binding.go
│   └── revocation_binding.go
│
├── routing/
│   ├── federated_route.go
│   ├── destination_resolution.go
│   └── routing_policy_binding.go
│
├── transport/
│   ├── federated_transport.go
│   ├── encrypted_exchange.go
│   └── connection_recovery.go
│
└── verification/
    ├── federation_test.go
    └── untrusted_peer_test.go
```

Deployment AIndependent Vimbai

Deployment BIndependent Vimbai

Approved federated exchange

Authenticated, authorised and encrypted communication

Independent Vimbai installations shall not require a central Vimbai-operated Gateway to communicate where approved direct federation is available.

Federation trust policy remains authoritative outside the Gateway.

### PART XLIV — External integrations

### 76\. Integration boundaries

The Go Gateway shall provide approved ingress for external integrations involving accounting systems, banking, mobile money, government systems, tax authorities, insurance, payroll, logistics, manufacturing and other external providers.

Platform Integrations shall own provider-specific connectivity, mapping and workflows.

The Gateway shall not implement external financial service connectors independently.

It shall not become a payment processor, settlement network or custodian of user funds.

### PART XLV — Privacy

### 77\. Privacy-preserving infrastructure

```text
internal/privacy/
├── privacy_contract.go
├── data_classification_binding.go
├── disclosure_binding.go
├── metadata_minimization.go
├── credential_redaction.go
├── header_redaction.go
├── path_redaction.go
├── query_redaction.go
├── diagnostic_redaction.go
├── temporary_buffer_policy.go
└── privacy_test.go
```

The Gateway shall avoid recording:

* Passwords.

* Bearer tokens.

* Encryption keys.

* Complete financial request bodies.

* Confidential document contents.

* Unnecessary personal information.

* Sensitive query parameters.

Operational evidence shall be sufficient for diagnosis without unnecessarily exposing financial information.

### PART XLVI — Caching

### 78\. Infrastructure cache binding

```text
internal/cachebinding/
├── cache_contract.go
├── cache_namespace.go
├── cache_key.go
├── cache_policy_binding.go
├── cache_invalidation.go
├── authority_evidence_cache.go
├── route_snapshot_cache.go
├── public_response_cache.go
└── cache_isolation_test.go
```

The Gateway may maintain bounded infrastructure-local caches where justified.

Platform Cache shall remain authoritative for general-purpose shared caching.

Protected financial responses must not be cached across users, Books or organisations without an explicitly approved isolation and disclosure contract.

A cached access decision must not remain valid indefinitely after authority has been revoked.

### PART XLVII — Configuration

### 79\. Expanded configuration hierarchy

```text
config/
├── config.go
├── services.json
├── README.md
│
├── schemas/
│   ├── gateway.schema.json
│   ├── listener.schema.json
│   ├── routing.schema.json
│   ├── upstream.schema.json
│   ├── admission.schema.json
│   ├── resilience.schema.json
│   └── resources.schema.json
│
├── defaults/
│   ├── gateway.json
│   ├── transport.json
│   ├── admission.json
│   └── resilience.json
│
└── examples/
    ├── development.json
    ├── self-hosted.json
    ├── enterprise.json
    └── federated.json
```

```text
internal/configuration/
├── configuration.go
├── configuration_source.go
├── configuration_loader.go
├── environment_binding.go
├── secret_reference_binding.go
├── configuration_validation.go
├── configuration_revision.go
├── configuration_snapshot.go
├── configuration_reload.go
├── configuration_activation.go
├── configuration_rollback.go
└── configuration_test.go
```

### 80\. Configuration principles

Operational limits shall be configurable rather than permanently hardcoded.

This includes:

| Resource         | Configurable policy                   |
| ---------------- | ------------------------------------- |
| Connections      | Maximum active connections            |
| Requests         | Admission and concurrency budgets     |
| Headers          | Maximum permitted header size         |
| Bodies           | Operation-specific transfer budgets   |
| Streams          | Concurrent streams and idle policies  |
| Memory           | Buffer and allocation budgets         |
| Retries          | Eligibility, attempts and deadlines   |
| Circuit breakers | Thresholds and isolation groups       |
| Caches           | Capacity, expiration and invalidation |
| Transport        | Timeouts and pool configuration       |
| Shutdown         | Drain deadlines                       |

Secure defaults are still necessary. Configurability must not permit disabling mandatory security invariants without an approved architectural change.

### PART XLVIII — Resource management

### 81\. Resource-aware Gateway

```text
internal/resources/
├── resource_context.go
├── resource_budget.go
├── resource_usage.go
├── resource_monitor.go
│
├── memory/
│   ├── buffer_pool.go
│   ├── memory_budget.go
│   └── memory_pressure.go
│
├── connections/
│   ├── connection_budget.go
│   ├── socket_budget.go
│   └── file_descriptor_budget.go
│
├── execution/
│   ├── goroutine_budget.go
│   ├── queue_budget.go
│   └── concurrent_request_budget.go
│
├── bandwidth/
│   ├── ingress_budget.go
│   ├── egress_budget.go
│   └── stream_budget.go
│
└── verification/
    ├── resource_exhaustion_test.go
    └── bounded_resource_test.go
```

The Gateway shall scale according to available infrastructure rather than impose a fixed universal capacity.

### PART XLIX — Health and readiness

### 82\. Health infrastructure

```text
internal/health/
├── health.go
├── health_registry.go
├── health_status.go
├── liveness.go
├── readiness.go
├── startup_health.go
├── dependency_health.go
├── upstream_health.go
├── degraded_state.go
├── health_evidence.go
└── health_test.go
```

Proposed health interfaces:

| Endpoint                      | Purpose                              |
| ----------------------------- | ------------------------------------ |
| /health/live                  | Gateway process liveness             |
| /health/ready                 | Ability to admit appropriate traffic |
| /health/startup               | Startup completion                   |
| Protected diagnostic endpoint | Detailed dependency evidence         |

These are proposed routes, not verified existing endpoints.

Health responses must reflect actual evidence.

An upstream service being unreachable shall not automatically mean the entire Gateway process is unhealthy.

### PART L — Observability

### 83\. Operational observability

```text
internal/observability/
├── observation_context.go
├── observation_registry.go
│
├── logging/
│   ├── structured_logger.go
│   ├── request_logging.go
│   ├── failure_logging.go
│   └── redaction_binding.go
│
├── metrics/
│   ├── request_metrics.go
│   ├── latency_metrics.go
│   ├── connection_metrics.go
│   ├── throughput_metrics.go
│   ├── retry_metrics.go
│   ├── breaker_metrics.go
│   ├── admission_metrics.go
│   └── resource_metrics.go
│
├── tracing/
│   ├── trace_context.go
│   ├── request_trace.go
│   ├── upstream_trace.go
│   └── correlation_binding.go
│
└── verification/
    ├── observability_test.go
    └── sensitive_data_test.go
```

Metrics should avoid uncontrolled label cardinality.

Individual Book identifiers, transaction identifiers and personal identities should not automatically become metric labels.

### PART LI — Audit integration

### 84\. Infrastructure audit evidence

```text
internal/auditbinding/
├── audit_contract.go
├── ingress_evidence.go
├── authentication_evidence.go
├── access_decision_reference.go
├── configuration_change_evidence.go
├── administrative_action_evidence.go
├── transport_failure_evidence.go
└── audit_binding_test.go
```

Gateway evidence may establish that a request was received, authenticated, admitted or forwarded.

It cannot independently establish that a financial operation was correctly posted.

Audit and Security remain authoritative for their respective evidence requirements.

### PART LII — Administration

### 85\. Gateway control plane

```text
internal/administration/
├── administration_contract.go
├── administrative_context.go
├── configuration_inspection.go
├── configuration_reload_binding.go
├── route_inspection.go
├── upstream_inspection.go
├── connection_inspection.go
├── drain_binding.go
├── diagnostic_binding.go
└── administration_test.go
```

Administrative endpoints shall be protected and isolated from ordinary public traffic.

The Gateway must not create an independent superuser capable of bypassing Vimbai's Security, Books, Tenancy or Ledger Core requirements.

### PART LIII — Recovery

### 86\. Infrastructure recovery

```text
internal/recovery/
├── recovery.go
├── recovery_context.go
├── recovery_policy.go
├── upstream_recovery.go
├── connection_recovery.go
├── configuration_recovery.go
├── catalogue_recovery.go
├── stream_recovery_binding.go
├── operation_reconciliation_binding.go
└── recovery_test.go
```

Recovery shall restore network infrastructure without independently replaying uncertain financial operations.

Durable business recovery remains the responsibility of the authoritative engine.

### PART LIV — Compatibility

### 87\. Existing interface preservation

```text
internal/compatibility/
├── compatibility.go
├── compatibility_profile.go
├── compatibility_registry.go
│
├── routes/
│   ├── legacy_route.go
│   ├── version_alias.go
│   └── prefix_compatibility.go
│
├── identity/
│   ├── legacy_user_claim.go
│   ├── legacy_identity_headers.go
│   └── token_profile_migration.go
│
├── books/
│   ├── legacy_book_context.go
│   └── membership_service_migration.go
│
├── configuration/
│   ├── environment_compatibility.go
│   └── catalogue_migration.go
│
└── verification/
    ├── compatibility_test.go
    └── migration_test.go
```

Compatibility must not preserve insecure behaviour indefinitely.

Security-sensitive legacy mechanisms shall have explicit migration and retirement criteria.

### PART LV — Error architecture

### 88\. Structured infrastructure errors

```text
internal/errors/
├── gateway_error.go
├── error_code.go
├── error_category.go
├── error_context.go
├── error_redaction.go
├── http_mapping.go
├── upstream_error_binding.go
│
├── categories/
│   ├── invalid_request.go
│   ├── authentication_required.go
│   ├── access_denied.go
│   ├── invalid_scope.go
│   ├── route_not_found.go
│   ├── unsupported_version.go
│   ├── rate_limit_exceeded.go
│   ├── resource_exhausted.go
│   ├── upstream_unavailable.go
│   ├── upstream_timeout.go
│   ├── circuit_open.go
│   ├── partial_response.go
│   └── uncertain_outcome.go
│
└── verification/
    ├── error_mapping_test.go
    └── error_redaction_test.go
```

### 89\. HTTP outcome mapping

| HTTP status | Infrastructure interpretation                 |
| ----------- | --------------------------------------------- |
| 400         | Invalid request representation                |
| 401         | Required authentication absent or invalid     |
| 403         | Authoritative access refusal                  |
| 404         | Unknown or intentionally undisclosed resource |
| 405         | Unsupported method                            |
| 413         | Request exceeds applicable transfer budget    |
| 415         | Unsupported representation                    |
| 429         | Admission rate exceeded                       |
| 502         | Upstream communication failure                |
| 503         | Service unavailable                           |
| 504         | Upstream response deadline exceeded           |

Authoritative business errors must retain their approved Wire representation.

An HTTP 504 response does not establish that a financial operation was rolled back.

### PART LVI — Complete request lifecycle

### 90\. Target processing sequence

1

Network connectionListener and transport security

2

Early admissionConnection and request budgets

3

Header sanitizationRemove untrusted authority assertions

4

Route resolutionOne authoritative operation descriptor

5

AuthenticationApproved identity evidence

6

Scope resolutionOrganisation and Book context

7

Security enforcementAuthoritative decisions and obligations

8

Authenticated admissionSubject, Book and workload budgets

9

Upstream selectionEligible destination and failure isolation

10

Request forwardingExact payload and operation identity

11

Authoritative executionRust application and domain components

12

Response forwardingPreserve actual outcome

13

Operational evidencePrivacy-preserving telemetry

This processing sequence shall be adapted to explicitly public operations without weakening the trusted-header and admission boundaries.

### PART LVII — Deployment architecture

### 91\. Supported deployment models

Self-hosted

Independent private installation

Single server

Small organisations and local networks

Distributed

Multiple Gateway instances

Enterprise

Isolated organisational infrastructure

Federated

Independent cooperating deployments

Hybrid

Private and approved cloud infrastructure

Deployment manifests shall remain under Vimbai's authoritative infrastructure hierarchy.

The Go Gateway shall not introduce a competing infrastructure orchestration system.

### 92\. Horizontal scalability

Clients

Deployment ingress / load balancer

Gateway A

Gateway B

Gateway N

Authoritative Vimbai services

Gateway instances should be replaceable without losing authoritative financial information.

Any shared operational state must have an explicit ownership and coordination contract.

### PART LVIII — Machine-readable contracts

### 93\. Gateway contract hierarchy

```text
contracts/
├── README.md
├── gateway-contract.schema.json
├── route-descriptor.schema.json
├── upstream-descriptor.schema.json
├── admission-contract.schema.json
├── resilience-contract.schema.json
├── configuration-contract.schema.json
├── requirements-registry.json
├── ownership-registry.json
│
├── authentication/
├── authorization/
├── tenancy/
├── books/
├── routing/
├── transport/
├── streaming/
├── idempotency/
├── errors/
└── conformance/
```

These contracts shall reference the authoritative repository-wide published contracts.

They shall not establish independent definitions of financial messages or security decisions.

### PART LIX — Normative specifications

### 94\. Gateway specifications

```text
specifications/
├── GATEWAY-SEMANTIC-CONTRACT.md
├── GATEWAY-LIFECYCLE.md
├── GATEWAY-ROUTING.md
├── GATEWAY-CATALOGUE.md
├── GATEWAY-PATH-SEMANTICS.md
├── GATEWAY-HTTP-PROXY.md
├── GATEWAY-TRANSPORT.md
├── GATEWAY-TLS.md
├── GATEWAY-HEADER-TRUST.md
├── GATEWAY-AUTHENTICATION.md
├── GATEWAY-AUTHORIZATION.md
├── GATEWAY-ZERO-TRUST.md
├── GATEWAY-TENANCY.md
├── GATEWAY-BOOK-CONTEXT.md
├── GATEWAY-ADMISSION.md
├── GATEWAY-RATE-LIMITING.md
├── GATEWAY-TRAFFIC-MANAGEMENT.md
├── GATEWAY-LOAD-BALANCING.md
├── GATEWAY-RETRY-SEMANTICS.md
├── GATEWAY-CIRCUIT-BREAKING.md
├── GATEWAY-FAILURE-ISOLATION.md
├── GATEWAY-CONCURRENCY.md
├── GATEWAY-STREAMING.md
├── GATEWAY-LARGE-TRANSFERS.md
├── GATEWAY-IDEMPOTENCY.md
├── GATEWAY-UNCERTAIN-OUTCOMES.md
├── GATEWAY-WIRE-BINDING.md
├── GATEWAY-DOCUMENT-TRANSPORT.md
├── GATEWAY-ENCRYPTED-BOOK-TRANSPORT.md
├── GATEWAY-MULTIMODAL-TRANSPORT.md
├── GATEWAY-REALTIME.md
├── GATEWAY-OFFLINE-SYNC.md
├── GATEWAY-FEDERATION.md
├── GATEWAY-PRIVACY.md
├── GATEWAY-RESOURCE-PROTECTION.md
├── GATEWAY-ERROR-SEMANTICS.md
└── GATEWAY-COMPATIBILITY.md
```

### PART LX — Mandatory engineering invariants

### 95\. Gateway guarantees

| ID     | Mandatory invariant                        |
| ------ | ------------------------------------------ |
| GW-001 | No financial arithmetic                    |
| GW-002 | No duplicate Ledger Core                   |
| GW-003 | No duplicate business authority            |
| GW-004 | Single authoritative service catalogue     |
| GW-005 | Deterministic route resolution             |
| GW-006 | Explicit route authentication              |
| GW-007 | Method-aware operation resolution          |
| GW-008 | Trusted identity evidence                  |
| GW-009 | Client identity-header removal             |
| GW-010 | Trusted proxy-chain validation             |
| GW-011 | Explicit token algorithm policy            |
| GW-012 | Token-purpose validation                   |
| GW-013 | Credential expiration enforcement          |
| GW-014 | Authoritative authorisation                |
| GW-015 | Mandatory obligation enforcement           |
| GW-016 | Organisation isolation                     |
| GW-017 | Book isolation                             |
| GW-018 | Revocation-aware access evidence           |
| GW-019 | No unauthorised upstream destinations      |
| GW-020 | Transport confidentiality                  |
| GW-021 | Upstream identity verification             |
| GW-022 | Exact monetary representation preservation |
| GW-023 | Identifier preservation                    |
| GW-024 | Signed payload preservation                |
| GW-025 | Bounded memory consumption                 |
| GW-026 | Bounded connection consumption             |
| GW-027 | Bounded goroutine creation                 |
| GW-028 | Bounded queue growth                       |
| GW-029 | Configurable resource budgets              |
| GW-030 | Streaming support                          |
| GW-031 | Backpressure support                       |
| GW-032 | Request cancellation propagation           |
| GW-033 | Deadline propagation                       |
| GW-034 | Replay-safe retry classification           |
| GW-035 | Stable financial operation identity        |
| GW-036 | No fabricated commitment outcomes          |
| GW-037 | Explicit uncertain outcomes                |
| GW-038 | Failure isolation                          |
| GW-039 | Controlled circuit recovery                |
| GW-040 | Fair traffic admission                     |
| GW-041 | Concurrent state isolation                 |
| GW-042 | Consistent configuration snapshots         |
| GW-043 | No inferred authoritative business events  |
| GW-044 | No independent payment settlement          |
| GW-045 | Encrypted Book opacity                     |
| GW-046 | Document-type extensibility                |
| GW-047 | Book-type extensibility                    |
| GW-048 | Offline-runtime independence               |
| GW-049 | Federated deployment compatibility         |
| GW-050 | Self-hosting compatibility                 |
| GW-051 | Privacy-preserving telemetry               |
| GW-052 | Accurate health evidence                   |
| GW-053 | Graceful shutdown                          |
| GW-054 | Historical interface compatibility         |
| GW-055 | Structured errors                          |
| GW-056 | Reproducible verification                  |
| GW-057 | No mandatory central Gateway dependency    |
| GW-058 | Requirement-to-evidence traceability       |
| GW-059 | No competing Security engine               |
| GW-060 | No unnecessary duplication of Wire         |

### PART LXI — Testing architecture

### 96\. Comprehensive test hierarchy

```text
tests/
├── support/
├── unit/
├── integration/
├── contracts/
├── catalogue/
├── routing/
├── authentication/
├── authorization/
├── security/
├── tenancy/
├── books/
├── headers/
├── admission/
├── ratelimit/
├── traffic/
├── loadbalancing/
├── resilience/
├── concurrency/
├── transport/
├── streaming/
├── transfers/
├── documents/
├── encrypted_books/
├── multimodal/
├── wire/
├── idempotency/
├── events/
├── realtime/
├── offline_sync/
├── federation/
├── privacy/
├── resources/
├── health/
├── observability/
├── compatibility/
├── migration/
├── fuzzing/
├── fault_injection/
├── security_adversarial/
├── end_to_end/
└── scale/
```

Package-level Go tests should remain beside their implementations where appropriate.

The root `tests/` hierarchy is intended primarily for cross-package and system-level verification.

### 97\. Mandatory acceptance scenarios

| Scenario                           | Required result                                       |
| ---------------------------------- | ----------------------------------------------------- |
| Forged user identity header        | Removed                                               |
| Forged Book role                   | Removed                                               |
| Conflicting JWT identity claims    | Refused                                               |
| Expired token                      | Refused                                               |
| Refresh token used as access token | Refused                                               |
| Revoked Book access                | Protected operation refused                           |
| Unknown route                      | Not forwarded                                         |
| Ambiguous route prefix             | Rejected or deterministically resolved                |
| Invalid route catalogue            | Not activated                                         |
| Large encrypted Book               | Bounded-memory transfer                               |
| Slow client                        | Controlled resource consumption                       |
| Upstream failure                   | Appropriate isolated failure                          |
| Lost financial response            | Uncertain outcome preserved                           |
| Repeated financial operation       | Authoritative idempotency preserved                   |
| Ordinary validation error          | Does not incorrectly trip upstream breaker            |
| Signed payload                     | Exact required bytes preserved                        |
| Untrusted upstream address         | Refused                                               |
| Gateway restart                    | No loss of authoritative financial state              |
| Concurrent configuration reload    | Consistent request snapshot                           |
| Organisation A overload            | Organisation B protected where infrastructure permits |
| New document type                  | No Gateway redesign                                   |
| New Book type                      | No Gateway redesign                                   |

### PART LXII — Security adversarial testing

### 98\. Security verification

```text
tests/security_adversarial/
├── identity_header_spoofing_test.go
├── book_header_spoofing_test.go
├── forwarded_address_spoofing_test.go
├── token_algorithm_test.go
├── token_purpose_test.go
├── token_expiration_test.go
├── conflicting_claims_test.go
├── route_prefix_bypass_test.go
├── version_alias_bypass_test.go
├── path_traversal_test.go
├── ambiguous_path_test.go
├── request_smuggling_test.go
├── malformed_headers_test.go
├── unauthorized_destination_test.go
├── ssrf_protection_test.go
├── redirect_policy_test.go
├── cross_tenant_access_test.go
├── cross_book_access_test.go
├── stale_authority_test.go
├── credential_leakage_test.go
├── slow_request_test.go
├── oversized_request_test.go
├── connection_exhaustion_test.go
└── goroutine_exhaustion_test.go
```

### PART LXIII — Fault injection

### 99\. Resilience verification

```text
tests/fault_injection/
├── upstream_unavailable_test.go
├── connection_reset_test.go
├── response_lost_after_commit_test.go
├── partial_upload_test.go
├── partial_download_test.go
├── interrupted_stream_test.go
├── identity_unavailable_test.go
├── security_unavailable_test.go
├── tenancy_unavailable_test.go
├── catalogue_reload_failure_test.go
├── certificate_rotation_failure_test.go
├── circuit_breaker_recovery_test.go
├── resource_pressure_test.go
├── gateway_restart_test.go
└── graceful_shutdown_test.go
```

Fault-injection tests shall distinguish failures before transmission, failures during transmission and failures after an upstream may have committed an operation.

### PART LXIV — Performance benchmarks

### 100\. Benchmark hierarchy

```text
benchmarks/
├── routing_benchmark_test.go
├── catalogue_benchmark_test.go
├── authentication_benchmark_test.go
├── header_processing_benchmark_test.go
├── admission_benchmark_test.go
├── rate_limit_benchmark_test.go
├── proxy_benchmark_test.go
├── connection_pool_benchmark_test.go
├── concurrent_requests_benchmark_test.go
├── streaming_benchmark_test.go
├── large_document_benchmark_test.go
├── encrypted_book_benchmark_test.go
├── realtime_benchmark_test.go
├── memory_usage_benchmark_test.go
└── horizontal_scale_benchmark_test.go
```

### 101\. Required performance evidence

| Metric                 | Verification requirement           |
| ---------------------- | ---------------------------------- |
| Request throughput     | Measured under defined workload    |
| Median latency         | Measured                           |
| Tail latency           | p95 and p99 measurements           |
| Memory consumption     | Measured under sustained load      |
| Connection utilisation | Measured                           |
| Goroutine growth       | Bounded and measured               |
| Stream throughput      | Measured                           |
| Retry amplification    | Measured                           |
| Failure recovery       | Measured                           |
| Tenant isolation       | Verified under competing workloads |

No fixed throughput claim shall be made without hardware, workload and configuration evidence.

### PART LXV — Fixtures and test data

### 102\. Verification datasets

```text
testdata/
├── catalogues/
│   ├── valid/
│   ├── invalid/
│   └── historical/
├── configurations/
├── routes/
├── tokens/
├── certificates/
├── headers/
├── identity_evidence/
├── tenancy_evidence/
├── book_evidence/
├── financial_requests/
├── financial_responses/
├── documents/
├── encrypted_books/
├── multimodal/
├── event_messages/
├── sync_packages/
├── malformed_requests/
└── conformance_vectors/
```

Only synthetic credentials, financial records and test certificates shall be used.

### PART LXVI — Engineering tools

### 103\. Verification utilities

```text
tools/
├── cataloguecheck/
├── routeaudit/
├── contractcheck/
├── configcheck/
├── dependencycheck/
├── securitycheck/
├── compatibilitycheck/
├── loadtest/
├── streamtest/
└── evidence/
```

Existing repository-wide tools shall be reused where equivalent capabilities already exist.

The Gateway must not create competing service catalogue generators or address-audit systems.

### PART LXVII — Complete documentation hierarchy

### 104\. Master documentation

```text
gateway/go/
├── AGENTS.md
├── DESIGN.md
├── GATEWAY-CONTRACT.md
├── README.md
└── CHANGELOG.md
```

The existing `DESIGN.md` shall be expanded into this comprehensive architecture.

The `GATEWAY-CONTRACT.md` shall establish normative requirements and ownership boundaries.

### 105\. Supporting design documents

```text
docs/
├── RESPONSIBILITY_BOUNDARIES.md
├── DEPENDENCY_CONTRACT.md
├── DATA_MODEL.md
├── INVARIANTS.md
├── BOOTSTRAP.md
├── LIFECYCLE.md
├── SERVER_ARCHITECTURE.md
├── LISTENER_ARCHITECTURE.md
├── SERVICE_CATALOGUE.md
├── ROUTING.md
├── ROUTE_VERSIONING.md
├── SERVICE_DISCOVERY.md
├── UPSTREAM_MANAGEMENT.md
├── REVERSE_PROXY.md
├── TRANSPORT.md
├── PROTOCOLS.md
├── REQUEST_PROCESSING.md
├── RESPONSE_PROCESSING.md
├── HEADER_SECURITY.md
├── AUTHENTICATION.md
├── AUTHORIZATION.md
├── ZERO_TRUST.md
├── TENANCY.md
├── BOOK_CONTEXT.md
├── ADMISSION_CONTROL.md
├── RATE_LIMITING.md
├── RESOURCE_QUOTAS.md
├── TRAFFIC_MANAGEMENT.md
├── LOAD_BALANCING.md
├── RESILIENCE.md
├── RETRY_SEMANTICS.md
├── CIRCUIT_BREAKING.md
├── FAILURE_ISOLATION.md
├── CONCURRENCY.md
├── STREAMING.md
├── LARGE_TRANSFERS.md
├── IDEMPOTENCY.md
├── UNCERTAIN_OUTCOMES.md
├── DOCUMENT_TRANSPORT.md
├── ENCRYPTED_BOOK_TRANSPORT.md
├── MULTIMODAL_TRANSPORT.md
├── REALTIME.md
├── OFFLINE_OPERATION.md
├── DISTRIBUTED_OPERATION.md
├── FEDERATION.md
├── PRIVACY.md
├── CACHE_INTEGRATION.md
├── CONFIGURATION.md
├── RESOURCE_MANAGEMENT.md
├── HEALTH_AND_READINESS.md
├── OBSERVABILITY.md
├── AUDIT_EVIDENCE.md
├── ADMINISTRATION.md
├── RECOVERY.md
├── COMPATIBILITY.md
├── ERROR_SEMANTICS.md
├── SCALABILITY.md
├── PERFORMANCE.md
├── MIGRATION.md
├── VERIFICATION.md
├── IMPLEMENTATION_PLAN.md
└── READINESS.md
```

### PART LXVIII — Integration documentation

### 106\. Cross-component contracts

```text
docs/integration/
├── RUST_GATEWAY_INTEGRATION.md
├── WIRE_INTEGRATION.md
├── DATABASE_INTEGRATION.md
├── COMMON_INTEGRATION.md
├── APPLICATION_INTEGRATION.md
├── RUNTIME_INTEGRATION.md
├── SECURITY_INTEGRATION.md
├── ACCESS_CONTROL_INTEGRATION.md
├── RBAC_INTEGRATION.md
├── ABAC_INTEGRATION.md
├── PLATFORM_IDENTITY_INTEGRATION.md
├── DOMAIN_IDENTITY_INTEGRATION.md
├── TENANCY_INTEGRATION.md
├── BOOKS_INTEGRATION.md
├── DOCUMENTS_INTEGRATION.md
├── MULTIMODAL_INTEGRATION.md
├── INTELLIGENCE_INTEGRATION.md
├── LEDGER_CORE_INTEGRATION.md
├── LEDGER_SERVICES_INTEGRATION.md
├── ACCOUNTING_INTEGRATION.md
├── REPORTING_INTEGRATION.md
├── CALCULATIONS_INTEGRATION.md
├── ACTUARIAL_INTEGRATION.md
├── INVENTORY_INTEGRATION.md
├── CATALOGUE_INTEGRATION.md
├── TRANSPORT_DOMAIN_INTEGRATION.md
├── EVENTS_INTEGRATION.md
├── WEBHOOKS_INTEGRATION.md
├── NOTIFICATIONS_INTEGRATION.md
├── ALERTS_INTEGRATION.md
├── OFFLINE_SYNC_INTEGRATION.md
├── PLATFORM_INTEGRATIONS_CONTRACT.md
├── GRAPHQL_INTEGRATION.md
├── CACHE_INTEGRATION.md
├── MONETIZATION_INTEGRATION.md
├── ADMIN_INTEGRATION.md
├── AUDIT_INTEGRATION.md
├── COMPLIANCE_INTEGRATION.md
├── API_SERVER_INTEGRATION.md
├── LOCAL_RUNTIME_INTEGRATION.md
├── SYNC_SERVER_INTEGRATION.md
├── WORKER_INTEGRATION.md
├── MOBILE_INTEGRATION.md
├── DESKTOP_INTEGRATION.md
├── WEB_INTEGRATION.md
└── EXTERNAL_CLIENT_INTEGRATION.md
```

Each integration document shall describe the Go Gateway's actual interface with the authoritative component.

It shall not reproduce that component's complete design.

### PART LXIX — Architecture documentation

### 107\. Detailed architecture models

```text
docs/architecture/
├── overview.md
├── dependency-architecture.md
├── responsibility-boundaries.md
├── deployment-model.md
├── network-model.md
├── request-lifecycle-model.md
├── routing-model.md
├── service-catalogue-model.md
├── trust-boundary-model.md
├── authentication-model.md
├── authorization-model.md
├── tenancy-model.md
├── book-context-model.md
├── admission-model.md
├── rate-limit-model.md
├── traffic-model.md
├── resilience-model.md
├── failure-isolation-model.md
├── concurrency-model.md
├── streaming-model.md
├── encrypted-transfer-model.md
├── idempotency-model.md
├── uncertain-outcome-model.md
├── realtime-model.md
├── offline-model.md
├── distributed-model.md
├── federation-model.md
├── privacy-model.md
├── resource-model.md
└── verification-model.md
```

### PART LXX — Subsystem documentation

### 108\. Independent subsystem contracts

```text
docs/subsystems/
├── foundation/
├── bootstrap/
├── lifecycle/
├── server/
├── listeners/
├── catalogue/
├── routing/
├── discovery/
├── upstream/
├── proxy/
├── transport/
├── protocols/
├── request/
├── response/
├── headers/
├── context/
├── authentication/
├── authorization/
├── identitybinding/
├── securitybinding/
├── tenancybinding/
├── bookbinding/
├── admission/
├── ratelimit/
├── quotas/
├── traffic/
├── loadbalancing/
├── resilience/
│   ├── retry/
│   ├── circuitbreaker/
│   ├── bulkheads/
│   ├── failover/
│   └── uncertainty/
├── concurrency/
├── streaming/
├── transfers/
├── idempotencybinding/
├── wirebinding/
├── documentbinding/
├── containerbinding/
├── multimodalbinding/
├── eventbinding/
├── realtime/
├── syncbinding/
├── federation/
├── privacy/
├── cachebinding/
├── configuration/
├── resources/
├── health/
├── observability/
├── auditbinding/
├── administration/
├── diagnostics/
├── recovery/
├── compatibility/
└── errors/
```

Every approved subsystem shall have an independently traceable design contract.

### PART LXXI — Per-file documentation

### 109\. Documentation mirroring

```text
docs/components/
├── main.md
├── events.md
├── go.mod.md
│
├── config/
│   ├── config.md
│   └── services.json.md
│
├── middleware/
│   ├── auth.md
│   ├── book_context.md
│   ├── circuit_breaker.md
│   ├── ratelimit.md
│   └── retry.md
│
├── utils/
│   └── jwt.md
│
└── internal/
    ├── routing/
    │   ├── router.md
    │   ├── route.md
    │   ├── route_table.md
    │   ├── route_snapshot.md
    │   ├── route_resolution.md
    │   └── matching/
    │       ├── exact_match.md
    │       ├── segment_match.md
    │       ├── prefix_match.md
    │       ├── parameter_match.md
    │       ├── method_match.md
    │       └── host_match.md
    │
    └── ...all approved source components
```

### 110\. Mandatory per-file documentation standard

Each substantive source file shall have a design contract containing:

```text
DOCUMENT_ID
COMPONENT_PATH
BASELINE_COMMIT
STATUS
PURPOSE
SCOPE
OWNERSHIP
RESPONSIBILITIES
NON_RESPONSIBILITIES
DEPENDENCIES
CONSUMERS
PUBLIC_CONTRACT
INPUTS
OUTPUTS
PRECONDITIONS
POSTCONDITIONS
INVARIANTS
DATA_TYPES
ALGORITHMS
STATE_MODEL
STATE_TRANSITIONS
NETWORK_BEHAVIOUR
TRANSPORT_REQUIREMENTS
SECURITY_REQUIREMENTS
PRIVACY_REQUIREMENTS
AUTHORITY_REQUIREMENTS
VALIDATION
CONCURRENCY
CANCELLATION
IDEMPOTENCY
RETRY_SEMANTICS
RESOURCE_REQUIREMENTS
SCALABILITY
OFFLINE_BEHAVIOUR
DISTRIBUTED_BEHAVIOUR
FAILURE_SEMANTICS
RECOVERY
OBSERVABILITY
COMPATIBILITY
MIGRATION_REQUIREMENTS
TEST_REQUIREMENTS
ACCEPTANCE_CRITERIA
FREEZE_CRITERIA
TRACEABILITY_MATRIX
```

Inapplicable requirements shall be explicitly justified.

No file should receive a design document containing only generic descriptions or repeated boilerplate.

### PART LXXII — Operational documentation

### 111\. Operations manuals

```text
docs/operations/
├── installation.md
├── self-hosting.md
├── configuration.md
├── service-catalogue-management.md
├── certificate-management.md
├── identity-key-rotation.md
├── trusted-proxy-configuration.md
├── route-management.md
├── upstream-management.md
├── rate-limit-management.md
├── admission-management.md
├── resilience-management.md
├── streaming-operations.md
├── large-transfer-operations.md
├── encrypted-book-transfer.md
├── federation-operations.md
├── scaling.md
├── monitoring.md
├── graceful-shutdown.md
├── disaster-recovery.md
├── security-incident-integration.md
└── troubleshooting.md
```

### PART LXXIII — Verification documentation

### 112\. Verification hierarchy

```text
docs/verification/
├── test-strategy.md
├── acceptance-matrix.md
├── catalogue-verification.md
├── routing-verification.md
├── authentication-verification.md
├── authorization-verification.md
├── security-verification.md
├── tenancy-verification.md
├── book-isolation-verification.md
├── rate-limit-verification.md
├── resilience-verification.md
├── concurrency-verification.md
├── streaming-verification.md
├── encrypted-transfer-verification.md
├── financial-idempotency-verification.md
├── offline-verification.md
├── federation-verification.md
├── compatibility-verification.md
├── performance-verification.md
└── scalability-verification.md
```

### 113\. Evidence hierarchy

```text
docs/evidence/
├── repository-baseline.md
├── architectural-decisions.md
├── dependency-evidence.md
├── consumer-inventory.md
├── route-inventory.md
├── contract-reconciliation.md
├── security-evidence/
├── integration-evidence/
├── test-evidence/
├── benchmark-evidence/
├── migration-evidence/
├── deployment-evidence/
└── readiness-evidence/
```

### PART LXXIV — Implementation roadmap

### 114\. Ordered implementation phases

| Phase | Required work                                          |
| ----- | ------------------------------------------------------ |
| 1     | Complete repository discovery                          |
| 2     | Expand existing DESIGN.md                              |
| 3     | Reconcile applicable AGENTS and ADRs                   |
| 4     | Audit Rust Gateway and API Server contracts            |
| 5     | Audit authoritative service catalogue                  |
| 6     | Establish responsibility boundaries                    |
| 7     | Correct public-route matching                          |
| 8     | Correct JWT validation                                 |
| 9     | Correct trusted-header processing                      |
| 10    | Correct Book context enforcement                       |
| 11    | Correct trusted-proxy handling                         |
| 12    | Correct rate-limit identity selection                  |
| 13    | Activate validated route-specific admission            |
| 14    | Establish strict configuration validation              |
| 15    | Remove unsafe automatic financial retries              |
| 16    | Establish authoritative idempotency binding            |
| 17    | Reconcile existing event emission                      |
| 18    | Establish managed server lifecycle                     |
| 19    | Establish bounded request processing                   |
| 20    | Establish streaming reverse proxy                      |
| 21    | Establish connection-pool management                   |
| 22    | Establish unified resilience infrastructure            |
| 23    | Establish failure isolation                            |
| 24    | Establish resource-aware concurrency                   |
| 25    | Reconcile Security enforcement contracts               |
| 26    | Reconcile Tenancy and Books contracts                  |
| 27    | Reconcile Wire contracts                               |
| 28    | Establish large document transfer                      |
| 29    | Establish encrypted Book transfer                      |
| 30    | Establish Multimodal transport                         |
| 31    | Establish real-time communication                      |
| 32    | Establish Offline Sync transport                       |
| 33    | Establish approved federation support                  |
| 34    | Establish observability and audit bindings             |
| 35    | Complete compatibility migration                       |
| 36    | Complete adversarial verification                      |
| 37    | Complete fault-injection verification                  |
| 38    | Complete end-to-end financial verification             |
| 39    | Complete performance and scalability testing           |
| 40    | Complete per-file documentation                        |
| 41    | Complete D4 design assessment                          |
| 42    | Complete implementation and production-readiness gates |

The immediate priority is correcting trust boundaries, unsafe retries and unbounded buffering—not introducing additional protocols or deployment complexity.

### PART LXXV — Readiness assessment

### 115\. D4 design-review checklist

### Gateway D4 review

0/22

Complete repository discovery

Existing DESIGN.md reconciled

Rust Gateway responsibility boundaries

Authoritative catalogue contract

Route matching and version semantics

Identity and JWT contracts

Trusted-header contract

Security enforcement contract

Tenancy and Books integration

Admission and rate-limit contracts

Financial retry and idempotency contract

Authoritative event migration

Streaming and transfer contracts

Resource protection contract

Concurrency and resilience contracts

Encrypted Book transport contract

Universal document transport contract

Offline and federation contracts

Compatibility and migration plans

Per-file design contracts

Requirement-to-test traceability

Architectural conflicts resolved

Manual review checklist. Completing it does not independently certify D4 readiness.

### 116\. Production-readiness gates

The Gateway must additionally demonstrate:

* Successful compilation.

* Passing Go tests.

* Passing race-detector verification.

* Successful static analysis.

* Dependency vulnerability assessment.

* Rust and Go contract conformance.

* End-to-end financial correctness.

* Security adversarial verification.

* Bounded-memory streaming.

* Failure-isolation verification.

* Graceful recovery.

* Measured scalability.

* Reproducible deployment.

### PART LXXVI — Repository inspection status

### 117\. Verified and outstanding work

| Component                                     | Status                     |
| --------------------------------------------- | -------------------------- |
| Actual repository accessed                    | Verified                   |
| Inspection commit pinned                      | Verified                   |
| Existing directory inventory                  | Complete                   |
| Existing DESIGN.md                            | Fully inspected            |
| Existing README.md                            | Fully inspected            |
| Existing go.mod                               | Fully inspected            |
| Existing main.go                              | Fully inspected            |
| Existing events.go                            | Fully inspected            |
| Existing config/config.go                     | Fully inspected            |
| Existing config/services.json                 | Partially inspected        |
| Existing authentication middleware            | Fully inspected            |
| Existing Book context middleware              | Fully inspected            |
| Existing JWT utility                          | Fully inspected            |
| Existing rate limiter                         | Fully inspected            |
| Existing retry middleware                     | Fully inspected            |
| Existing circuit breaker                      | Fully inspected            |
| Existing test inventory                       | Identified                 |
| Complete test-body audit                      | Outstanding                |
| Complete Rust Gateway reconciliation          | Outstanding                |
| Complete repository governance reconciliation | Outstanding                |
| Unpublished Security implementation           | Not independently verified |
| Expanded master design                        | Proposed above             |
| Previously discussed document families        | Included                   |
| Supporting documentation hierarchy            | Specified                  |
| Individual supporting documents               | Not separately authored    |
| Repository modifications                      | None                       |
| Compilation and tests                         | Not performed              |
| D4 certification                              | Outstanding                |

The proposed additional protocols, packages, deployment mechanisms and configuration schemas are architectural decisions requiring reconciliation and approval. They are not claims of currently implemented capabilities.

This response is the proposed expanded content for the existing `gateway/go/DESIGN.md`. The repository file itself has not been overwritten or submitted through a pull request.

### PART LXXVII — Ultimate architectural objective

### 118\. Universal Vimbai Go Gateway

Individuals

Households

Businesses

Governments

Institutions

Independent systems

### VIMBAI GO GATEWAY

Sovereign network ingress infrastructure

Zero-trust

Scalable

Resilient

Concurrent

Streaming

Distributed

Federated

Resource-aware

Self-hosted

Extensible

Observable

Privacy-first

Authoritative Vimbai Engine

Security

Identity

Books

Documents

Application

Runtime

Accounting

Ledger Core

Database

### 119\. Final architectural principle

Vimbai's infrastructure boundaries should remain:

| Component    | Fundamental purpose                                           |
| ------------ | ------------------------------------------------------------- |
| Go Gateway   | Safely transports and admits network requests                 |
| Rust Gateway | Dispatches authoritative operations                           |
| Wire         | Preserves information meaning across technological boundaries |
| Security     | Establishes authoritative security requirements               |
| Application  | Coordinates business operations                               |
| Runtime      | Coordinates execution                                         |
| Ledger Core  | Establishes financial correctness                             |
| Database     | Establishes durable persistence                               |

The Go Gateway must be powerful enough to serve global financial infrastructure while remaining incapable of independently altering authoritative financial truth.

It shall scale from small self-hosted installations to distributed international infrastructure without requiring duplication of Vimbai's financial, security or business engines.


## TRUST design upgrade: implementation handoff

Preserve existing owners, compatibility obligations and published interfaces. Treat the evidence packet as additional design and test requirements; do not enable behavior from documentation alone.

See [repository adoption and verification](../../review/BATCH-118-REPOSITORY-ADOPTION.md). The existing design above is retained verbatim. These additions are proposed requirements, not runtime evidence or blanket supersession.

**Batch 044 implementation handoff reconciliation.** Isolate profile and verify observed aliases and prefix rewrite, current protected scope, exact carrier and upstream status. Publication of a route is not posting authority or permission to broaden its owners. See [operation contracts](../../review/BATCH-044-OPERATION-INDEX.md) and [acceptance method](../../review/BATCH-044-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 043 compatibility and cutover reconciliation.** During candidate comparison, characterize each supported alias, method, path rewrite and version independently with echo fixture and protected-owner view. Preserve omitted versus explicit strip behavior as held by the qualified generation. Readiness and proxy success do not authorize or prove downstream effects. [Implementation gates](../../review/BATCH-043-IMPLEMENTATION-GATES.md) · [Synthetic verification contracts](../../review/BATCH-043-ACCEPTANCE-INDEX.md). The existing text remains intact. No runtime check was run.

**Batch 109 reconciliation.** Extend to each exact gateway file; scope routing, authorization, retries, advisory events and durable owner outcomes independently. See [depth review](../../review/BATCH-109-GATEWAY-ENGINE-PACKET.md).


## Implementation upgrade

Require a route-level operational result model that can report local gateway refusal, forwarding accepted, uncertain owner outcome and qualified owner completion without collapsing them into transport HTTP status.

## Proposed acceptance (NotRun)

Exercise four synthetic route results and compare provider call counters and receipt fields. A forwarded accepted result has no receipt; after verified original completion, exact same receipt is shown without replaying the business call.

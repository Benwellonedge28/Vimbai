Worked for 1m 4s

### VIMBAI API SERVER — COMPREHENSIVE DESIGN DOCUMENT

Target directory: `rust/apps/api-server/` Master design document: `API-SERVER-DESIGN.md` Normative contract: `API-SERVER-CONTRACT.md` Design readiness target: D4 Implementation language: Safe Rust Architectural classification: Application host and network-facing execution boundary Development approach: Expand and restructure the existing implementation without introducing a separate V2 server.

### PART I — EXISTING REPOSITORY

### 1\. Verified repository baseline

I have accessed the actual Vimbai repository again.

Repository: [Benwellonedge28/Vimbai](https://github.com/Benwellonedge28/Vimbai?utm_source=chatgpt.com)

Inspected commit:

```text
9b00ac0d9fee51f4003110d6c26720329a682256
```

The repository manager reports 144 directory entries under `rust/apps/api-server/`, including source files, integration tests and parity fixtures.

Unlike some of the proposed Vimbai crates, the API server already has a substantial implementation.

### 1.1 Existing source structure

```text
rust/apps/api-server/
├── Cargo.toml
├── src/
│   ├── accounting_book.rs
│   ├── accounting_standards.rs
│   ├── idempotency.rs
│   ├── identity.rs
│   ├── lib.rs
│   ├── limits.rs
│   ├── main.rs
│   ├── outbound.rs
│   ├── pagination.rs
│   ├── records.rs
│   ├── service_bank_feed.rs
│   ├── sockets.rs
│   └── tenancy_gate.rs
└── tests/
    ├── parity/
    └── ...existing integration tests
```

### 1.2 Existing source file sizes

Repository-reported source sizes, excluding tests

records.rs

616.5 KB

lib.rs

98.3 KB

identity.rs

82.8 KB

accounting_book.rs

60.3 KB

pagination.rs

16.6 KB

idempotency.rs

13.4 KB

accounting_standards.rs

11.4 KB

service_bank_feed.rs

9.7 KB

sockets.rs

5.2 KB

limits.rs

4.7 KB

tenancy_gate.rs

4.6 KB

outbound.rs

2.6 KB

main.rs

2.4 KB

The largest existing file is `records.rs`, at approximately 616 KB.

This makes responsibility-based decomposition particularly important. However, file size alone does not prove incorrectness. The restructuring must preserve existing functionality and move business logic to its authoritative owner wherever necessary.

### 2\. Verified package and runtime configuration

The existing Cargo package and executable shall retain their identities.

```toml
[package]
name = "vimbai_api"
version.workspace = true
edition.workspace = true
license.workspace = true
authors.workspace = true

[[bin]]
name = "vimbai-api"
path = "src/main.rs"
```

The existing implementation uses:

| Technology       | Existing responsibility                                      |
| ---------------- | ------------------------------------------------------------ |
| Axum 0.7         | HTTP routing and WebSockets                                  |
| Tokio 1          | Asynchronous execution                                       |
| Serde            | Serialization                                                |
| Serde JSON       | JSON request and response handling                           |
| Common           | Shared primitives and monetary representations               |
| Database adapter | Persistent records                                           |
| Wire adapter     | Existing calculation and serialization bridge                |
| Ledger Services  | Ledger-facing operations                                     |
| Application      | Calculation surface                                          |
| Automation Hands | Executable automation actions                                |
| Domain crates    | Financial and operational services                           |
| Platform crates  | Identity, tenancy, documents, events and supporting services |

The current executable supports:

* `VIMBAI_API_ADDR` for its listening address.

* `VIMBAI_API_WORKERS` for runtime worker configuration.

* Runtime worker defaults derived from available hardware parallelism.

* A governed router.

* Request concurrency and deadline configuration.

* Explicit runtime destruction after serving completes.

The default listening address is `0.0.0.0:8099`.

These existing capabilities shall be retained, subject to stronger deployment security and configuration validation.

### 3\. Verified architectural findings

The inspected source establishes several important facts.

| Component          | Existing behaviour                                                      |
| ------------------ | ----------------------------------------------------------------------- |
| lib.rs             | Calculator registry, HTTP composition and public modules                |
| records.rs         | Book-scoped record endpoints and numerous domain bindings               |
| identity.rs        | Accounts, authentication, roles, sessions, MFA and identity endpoints   |
| accounting_book.rs | Chart of accounts, journals, accounting operations and reports          |
| tenancy_gate.rs    | Book membership middleware                                              |
| main.rs            | Runtime creation and HTTP listener                                      |
| Cargo.toml         | Direct dependencies on numerous domain, calculation and platform crates |

### 3.1 Existing security concerns

The following are concrete findings from the inspected portions of the source, rather than hypothetical requirements.

| Finding                                                   | Required architectural correction                                                |
| --------------------------------------------------------- | -------------------------------------------------------------------------------- |
| Fixed development signing secret fallback                 | Production startup must refuse missing signing configuration                     |
| Gateway-injected X-User-Id and X-Book-ID                  | Require authenticated gateway provenance or independently verified identity      |
| Process-local session and refresh-token state             | Establish explicit restart and multi-instance session semantics through Identity |
| Prefix-based tenancy exemptions                           | Replace with exact route-level security classifications                          |
| Tenancy gate passes requests missing scope headers onward | Protected handlers must require verified scope by construction                   |
| Tenancy NotFound result passes onward                     | Establish explicit, consistent handling of nonexistent and inaccessible Books    |
| Fixed token and MFA policy constants                      | Consume validated Identity policy configuration                                  |
| Large central calculator registry                         | Reconcile with the authoritative Application calculation registry                |
| Extensive direct domain dependencies                      | Move reusable operation orchestration into Application                           |
| Synchronous domain calls inside asynchronous handlers     | Verify blocking isolation and bounded execution                                  |

These findings do not establish that every route is exploitable. Gateway protections, downstream checks and other middleware require further inspection.

Nevertheless, the target design must make the API server secure even when deployed independently of the gateway.

### 3.2 Additional verified findings

| Existing file           | Verified behaviour                              | Required improvement                                                 |
| ----------------------- | ----------------------------------------------- | -------------------------------------------------------------------- |
| limits.rs               | Semaphore-based admission and request deadlines | Resource-aware admission, tenant fairness and cancellation semantics |
| idempotency.rs          | Persistent claims and response replay           | Authoritative commitment recovery and operation-specific guarantees  |
| pagination.rs           | Cursor pagination, legacy arrays and NDJSON     | Storage-native pagination and bounded streaming                      |
| sockets.rs              | WebSocket upgrades and channel broadcasting     | Verified channel authority, bounded queues and revocation            |
| outbound.rs             | Plain HTTP webhook sender; HTTPS unsupported    | Secure transport through Integrations                                |
| service_bank_feed.rs    | Published bank-feed addresses                   | Preserve routes and enforce authoritative organisation scope         |
| accounting_standards.rs | Standards catalogue and Book-scoped operations  | Preserve authoritative Accounting ownership                          |

### 3.3 Existing operational settings and limits

| Setting                             | Existing value  |
| ----------------------------------- | --------------- |
| VIMBAI_API_MAX_IN_FLIGHT            | 256             |
| VIMBAI_API_TIMEOUT_MS               | 30,000          |
| Default pagination size             | 50              |
| Maximum pagination size             | 500             |
| Maximum stored idempotency response | 1,048,576 bytes |
| Refresh-token lifetime              | 7 days          |
| Password-reset lifetime             | 24 hours        |
| MFA code lifetime                   | 5 minutes       |
| MFA code attempts                   | 3               |
| Outbound HTTP read timeout          | 10 seconds      |

These values shall become validated, configurable operational policies where appropriate.

Vimbai must distinguish resource-protection limits from arbitrary business limitations. Protecting a server from an unbounded request is necessary; preventing a Book from holding millions of transactions because of a fixed collection limit is unacceptable.

### PART II — PURPOSE AND ARCHITECTURE

### 4\. Fundamental purpose

The API server shall become Vimbai's authoritative network-facing application host.

It shall expose Vimbai's capabilities to authorised clients without becoming the owner of the underlying business operations.

Supported consumers shall include mobile applications, desktop applications, browsers, self-hosted deployments, institutional systems, government systems, approved third-party integrations and federated Vimbai installations.

### 5\. Architectural position

Mobile

Desktop

Web

Institutions

Integrations

Federation

Gateway — where deployedExternal routing and ingress protection

### VIMBAI API SERVER

HTTP transport

Route composition

Authentication binding

Security enforcement

Request validation

Scope enforcement

Admission control

Streaming

Response mapping

Idempotency binding

Lifecycle

Observability

ApplicationAuthoritative shared use cases

Financial domains

Operational domains

Platform services

Security

Calculations

Automation Hands

Ledger CoreFinancial commitment

DatabaseDurable persistence

### 6\. Responsibility boundaries

| Component        | API server responsibility                                |
| ---------------- | -------------------------------------------------------- |
| Gateway          | Consume routing and trusted ingress contracts            |
| Wire             | Decode and encode canonical contracts                    |
| Application      | Invoke shared business use cases                         |
| Automation Hands | Invoke authorised automation bindings                    |
| Runtime          | Consume execution and resource mechanisms                |
| Ledger Core      | Never duplicate posting or financial invariants          |
| Ledger Services  | Expose authorised ledger queries                         |
| Accounting       | Expose accounting operations                             |
| Common           | Consume authoritative shared primitives                  |
| Security         | Enforce authoritative security decisions                 |
| Identity         | Bind verified authentication evidence                    |
| RBAC             | Consume role-based decisions                             |
| ABAC             | Consume attribute-based decisions                        |
| Tenancy          | Establish authoritative organisation and Book scope      |
| Books            | Expose Book lifecycle and configuration                  |
| Documents        | Expose document operations and content streams           |
| Database         | Compose persistence dependencies                         |
| Cache            | Consume authorised caching mechanisms                    |
| Events           | Expose event subscriptions                               |
| Notifications    | Expose notification operations                           |
| Webhooks         | Expose webhook configuration and delivery evidence       |
| Integrations     | Consume provider and secure outbound transport contracts |
| Offline Sync     | Expose applicable synchronisation operations             |
| Sync Server      | Preserve its specialised replication responsibility      |
| Worker           | Preserve background execution responsibility             |
| Local Runtime    | Preserve on-device execution responsibility              |
| Intelligence     | Expose authorised analysis and recommendations           |
| Multimodal       | Expose extraction and capture operations                 |
| Monetization     | Enforce applicable entitlement decisions                 |

### 7\. Fundamental guarantees

The API server shall be secure by default, deterministic where applicable, configurable, resource-aware, horizontally scalable, independently deployable, self-hostable, observable, recoverable and compatible with offline-first operation.

It must never return a successful financial commitment merely because a request was accepted, a task was queued or an operation was attempted.

### PART III — COMPLETE DIRECTORY STRUCTURE

### 8\. Expanded root hierarchy

```text
rust/apps/api-server/
├── AGENTS.md
├── Cargo.toml
├── README.md
├── API-SERVER-DESIGN.md
├── API-SERVER-CONTRACT.md
├── CHANGELOG.md
│
├── src/
│   ├── main.rs
│   ├── lib.rs
│   ├── error.rs
│   ├── result.rs
│   │
│   ├── bootstrap/
│   ├── configuration/
│   ├── composition/
│   ├── lifecycle/
│   ├── state/
│   ├── transport/
│   ├── routing/
│   ├── middleware/
│   ├── request/
│   ├── response/
│   ├── context/
│   ├── authentication/
│   ├── authorization/
│   ├── tenancy/
│   ├── security/
│   ├── entitlements/
│   ├── endpoints/
│   ├── dispatch/
│   ├── execution/
│   ├── idempotency/
│   ├── pagination/
│   ├── streaming/
│   ├── sockets/
│   ├── subscriptions/
│   ├── uploads/
│   ├── downloads/
│   ├── documents/
│   ├── queries/
│   ├── commands/
│   ├── batches/
│   ├── jobs/
│   ├── receipts/
│   ├── consistency/
│   ├── concurrency/
│   ├── admission/
│   ├── resources/
│   ├── cancellation/
│   ├── recovery/
│   ├── caching/
│   ├── outbound/
│   ├── integrations/
│   ├── offline/
│   ├── synchronization/
│   ├── distributed/
│   ├── federation/
│   ├── privacy/
│   ├── observability/
│   ├── health/
│   ├── administration/
│   ├── discovery/
│   ├── versioning/
│   ├── compatibility/
│   └── verification/
│
├── contracts/
├── specifications/
├── configuration/
├── deployment/
├── docs/
├── tests/
├── benches/
├── fixtures/
├── examples/
└── tools/
```

All additional directories below represent proposed architecture. They shall be introduced only when their contracts and implementations are approved.

Closely related components may be consolidated where separate files would unnecessarily fragment the implementation.

### PART IV — SERVER FOUNDATION

### 9\. Bootstrap

```text
src/bootstrap/
├── mod.rs
├── bootstrap.rs
├── startup_context.rs
├── startup_validation.rs
├── configuration_loading.rs
├── dependency_initialization.rs
├── runtime_binding.rs
├── listener_initialization.rs
├── startup_report.rs
│
├── modes/
│   ├── mod.rs
│   ├── development.rs
│   ├── production.rs
│   ├── self_hosted.rs
│   ├── embedded.rs
│   └── testing.rs
│
└── verification/
    ├── mod.rs
    ├── security_configuration.rs
    ├── dependency_compatibility.rs
    ├── schema_compatibility.rs
    └── capability_verification.rs
```

The existing `main.rs` shall become a minimal executable entry point.

Startup shall validate mandatory secrets, storage availability, contract compatibility, enabled capabilities and deployment security before accepting protected requests.

### 10\. Configuration

```text
src/configuration/
├── mod.rs
├── server_configuration.rs
├── configuration_loader.rs
├── configuration_validation.rs
├── configuration_sources.rs
├── configuration_revision.rs
├── configuration_errors.rs
│
├── network/
│   ├── mod.rs
│   ├── listener.rs
│   ├── transport_security.rs
│   ├── trusted_proxy.rs
│   └── connection_policy.rs
│
├── execution/
│   ├── mod.rs
│   ├── worker_configuration.rs
│   ├── concurrency_configuration.rs
│   ├── deadline_configuration.rs
│   └── resource_configuration.rs
│
├── policies/
│   ├── mod.rs
│   ├── request_policy.rs
│   ├── response_policy.rs
│   ├── streaming_policy.rs
│   └── deployment_policy.rs
│
└── dependencies/
    ├── mod.rs
    ├── database_configuration_binding.rs
    ├── identity_configuration_binding.rs
    ├── security_configuration_binding.rs
    └── integration_configuration_binding.rs
```

Configuration precedence shall be documented and deterministic.

Invalid production security settings must not silently fall back to insecure defaults.

### 11\. Composition

```text
src/composition/
├── mod.rs
├── application_composition.rs
├── dependency_container.rs
├── dependency_builder.rs
├── capability_composition.rs
├── router_composition.rs
├── middleware_composition.rs
│
├── bindings/
│   ├── mod.rs
│   ├── application.rs
│   ├── database.rs
│   ├── identity.rs
│   ├── tenancy.rs
│   ├── security.rs
│   ├── documents.rs
│   ├── events.rs
│   ├── automation.rs
│   ├── runtime.rs
│   └── integrations.rs
│
└── validation/
    ├── mod.rs
    ├── dependency_graph.rs
    ├── capability_consistency.rs
    └── composition_verification.rs
```

The API server is a composition root. It may assemble dependencies, but it must not become the location where reusable domain logic is implemented.

### 12\. Lifecycle

```text
src/lifecycle/
├── mod.rs
├── server_lifecycle.rs
├── startup.rs
├── readiness.rs
├── serving.rs
├── draining.rs
├── shutdown.rs
├── shutdown_signal.rs
├── connection_draining.rs
├── request_draining.rs
├── dependency_shutdown.rs
├── restart_binding.rs
└── lifecycle_verification.rs
```

Starting

Validating dependencies

Ready

Serving requests

Draining

Releasing dependencies

Stopped

During shutdown, the server shall stop admitting new work, allow appropriate in-flight operations to resolve, preserve uncertain outcomes and release dependencies in a defined order.

### 13\. Server state

```text
src/state/
├── mod.rs
├── server_state.rs
├── application_state_binding.rs
├── dependency_handles.rs
├── capability_snapshot.rs
├── configuration_snapshot.rs
├── lifecycle_state.rs
├── request_state.rs
└── state_verification.rs
```

Server state shall contain dependency handles and host-specific operational state.

It shall not become another database, session authority or financial state store.

### PART V — NETWORK TRANSPORT

### 14\. Transport

```text
src/transport/
├── mod.rs
├── transport_context.rs
├── listener.rs
├── connection.rs
│
├── http/
│   ├── mod.rs
│   ├── http_server.rs
│   ├── http_request.rs
│   ├── http_response.rs
│   ├── http_headers.rs
│   ├── content_negotiation.rs
│   ├── compression_binding.rs
│   └── protocol_errors.rs
│
├── tls/
│   ├── mod.rs
│   ├── tls_configuration.rs
│   ├── certificate_binding.rs
│   ├── certificate_rotation_binding.rs
│   ├── mutual_tls_binding.rs
│   └── transport_identity.rs
│
├── proxy/
│   ├── mod.rs
│   ├── trusted_proxy.rs
│   ├── forwarded_headers.rs
│   ├── gateway_provenance.rs
│   └── proxy_validation.rs
│
└── protocols/
    ├── mod.rs
    ├── http1.rs
    ├── http2_binding.rs
    ├── websocket_binding.rs
    ├── ndjson_binding.rs
    └── graphql_binding.rs
```

HTTP remains the existing transport foundation.

Additional protocol capabilities shall be enabled only when justified by published contracts and verified implementation support.

HTTP/3, gRPC and other transports may be considered later without duplicating Application operations.

### 15\. Routing

```text
src/routing/
├── mod.rs
├── router.rs
├── route_registry.rs
├── route_descriptor.rs
├── route_identity.rs
├── route_resolution.rs
├── route_registration.rs
├── route_validation.rs
│
├── metadata/
│   ├── mod.rs
│   ├── authentication_requirement.rs
│   ├── authorization_requirement.rs
│   ├── scope_requirement.rs
│   ├── entitlement_requirement.rs
│   ├── idempotency_requirement.rs
│   ├── resource_requirement.rs
│   └── response_contract.rs
│
├── mounting/
│   ├── mod.rs
│   ├── service_mount.rs
│   ├── prefix_mount.rs
│   ├── version_mount.rs
│   └── legacy_mount.rs
│
└── verification/
    ├── mod.rs
    ├── duplicate_route_detection.rs
    ├── ambiguous_route_detection.rs
    ├── route_coverage.rs
    ├── gateway_parity.rs
    └── security_metadata_coverage.rs
```

Every route must declare its applicable security and execution requirements.

A route lacking required metadata shall not be silently exposed.

The existing bank-feed prefix collision concerns shall be addressed through systematic route registration and collision verification.

### 16\. Middleware

```text
src/middleware/
├── mod.rs
├── middleware_stack.rs
├── request_identity.rs
├── correlation.rs
├── trusted_ingress.rs
├── admission.rs
├── deadline.rs
├── authentication.rs
├── scope.rs
├── authorization.rs
├── entitlement.rs
├── idempotency.rs
├── content_validation.rs
├── security_headers.rs
├── cors.rs
├── csrf_binding.rs
├── response_policy.rs
├── audit_binding.rs
├── observability.rs
└── middleware_verification.rs
```

Middleware ordering must be explicit and tested.

In particular, idempotency replay must never bypass current authentication, tenancy, disclosure or authorization requirements.

### PART VI — REQUEST AND RESPONSE CONTRACTS

### 17\. Request handling

```text
src/request/
├── mod.rs
├── request_context.rs
├── request_identity.rs
├── request_metadata.rs
├── request_validation.rs
│
├── extractors/
│   ├── mod.rs
│   ├── verified_actor.rs
│   ├── verified_book.rs
│   ├── verified_organisation.rs
│   ├── verified_authority.rs
│   ├── typed_body.rs
│   ├── typed_query.rs
│   ├── typed_path.rs
│   └── operation_identity.rs
│
├── decoding/
│   ├── mod.rs
│   ├── wire_binding.rs
│   ├── json_binding.rs
│   ├── multipart_binding.rs
│   ├── binary_binding.rs
│   └── streaming_binding.rs
│
└── validation/
    ├── mod.rs
    ├── schema_validation_binding.rs
    ├── content_type_validation.rs
    ├── parameter_validation.rs
    ├── scope_consistency.rs
    └── request_size_validation.rs
```

Missing, malformed and explicitly empty inputs must remain distinguishable.

A malformed financial request must not become an empty JSON object or silently acquire a zero monetary amount.

### 18\. Responses

```text
src/response/
├── mod.rs
├── response_builder.rs
├── response_context.rs
├── response_metadata.rs
├── status_mapping.rs
├── error_mapping.rs
├── wire_encoding.rs
├── response_headers.rs
│
├── representations/
│   ├── mod.rs
│   ├── json.rs
│   ├── collection.rs
│   ├── paginated.rs
│   ├── binary.rs
│   ├── streaming.rs
│   └── problem_details.rs
│
└── verification/
    ├── mod.rs
    ├── response_contract.rs
    ├── monetary_representation.rs
    ├── disclosure_validation.rs
    └── compatibility_validation.rs
```

### 19\. HTTP outcome mapping

| HTTP status | Intended meaning                                              |
| ----------- | ------------------------------------------------------------- |
| 200         | Successful operation or authorised retrieval                  |
| 201         | Resource created                                              |
| 202         | Accepted for processing; not necessarily completed            |
| 204         | Successful operation without response body                    |
| 400         | Malformed request                                             |
| 401         | Authentication required or invalid                            |
| 403         | Authenticated but not authorised                              |
| 404         | Resource unavailable under applicable disclosure policy       |
| 409         | State conflict or operation already in progress               |
| 412         | Required precondition failed                                  |
| 413         | Request exceeds applicable resource budget                    |
| 415         | Unsupported content type                                      |
| 422         | Semantically invalid request or conflicting idempotency reuse |
| 429         | Applicable rate or quota exceeded                             |
| 500         | Unexpected internal failure                                   |
| 503         | Required capability unavailable or server overloaded          |
| 504         | Upstream deadline exceeded, where applicable                  |

Legacy response shapes shall remain supported through explicit compatibility bindings.

A timeout response must not imply that a financial operation definitely failed.

### 20\. Execution context

```text
src/context/
├── mod.rs
├── execution_context.rs
├── request_context_binding.rs
├── application_context_binding.rs
├── actor_context.rs
├── book_context.rs
├── organisation_context.rs
├── device_context.rs
├── deployment_context.rs
├── temporal_context.rs
├── correlation_context.rs
├── authority_context.rs
├── policy_revision_binding.rs
└── context_verification.rs
```

The API server shall construct trusted Application context from verified evidence rather than arbitrary client-supplied identity fields.

### PART VII — END-TO-END SECURITY

### 21\. Authentication

```text
src/authentication/
├── mod.rs
├── authentication_binding.rs
├── authentication_context.rs
├── credential_extraction.rs
├── identity_verification.rs
├── authentication_outcome.rs
│
├── mechanisms/
│   ├── mod.rs
│   ├── bearer_token_binding.rs
│   ├── session_binding.rs
│   ├── api_credential_binding.rs
│   ├── device_identity_binding.rs
│   ├── service_identity_binding.rs
│   └── gateway_identity_binding.rs
│
├── sessions/
│   ├── mod.rs
│   ├── session_reference.rs
│   ├── session_validation.rs
│   ├── session_revocation_binding.rs
│   └── session_expiration_binding.rs
│
└── assurance/
    ├── mod.rs
    ├── mfa_evidence_binding.rs
    ├── step_up_binding.rs
    └── authentication_strength_binding.rs
```

The existing Identity platform crate shall remain authoritative for authentication mechanisms, token issuance, password security and MFA.

### 22\. Authorization

```text
src/authorization/
├── mod.rs
├── authorization_context.rs
├── authorization_request.rs
├── authorization_binding.rs
├── authorization_enforcement.rs
│
├── access_control/
│   ├── mod.rs
│   ├── rbac_binding.rs
│   ├── abac_binding.rs
│   ├── permission_binding.rs
│   └── delegation_binding.rs
│
├── resources/
│   ├── mod.rs
│   ├── resource_authorization.rs
│   ├── object_authorization.rs
│   ├── field_authorization.rs
│   ├── collection_authorization.rs
│   └── operation_authorization.rs
│
└── outcomes/
    ├── mod.rs
    ├── permit.rs
    ├── deny.rs
    ├── approval_required.rs
    ├── step_up_required.rs
    └── indeterminate.rs
```

Authorization must apply to individual resources and operations, not merely to endpoint access.

Permission to open a Book does not automatically establish permission to post transactions, view payroll or export confidential documents.

### 23\. Tenancy

```text
src/tenancy/
├── mod.rs
├── tenancy_gate.rs
├── tenancy_context.rs
├── membership_binding.rs
├── organisation_binding.rs
├── book_binding.rs
├── scope_resolution.rs
├── scope_validation.rs
│
├── access/
│   ├── mod.rs
│   ├── organisation_book_access.rs
│   ├── independent_book_access.rs
│   ├── invitation_access.rs
│   └── bookless_operation_access.rs
│
└── verification/
    ├── mod.rs
    ├── cross_tenant_protection.rs
    ├── cross_book_protection.rs
    ├── path_scope_validation.rs
    └── membership_revocation_binding.rs
```

The existing `tenancy_gate.rs` shall be strengthened and relocated into this subsystem.

The target implementation shall respect Vimbai's established organisation and Book membership model.

### 24\. Security enforcement

```text
src/security/
├── mod.rs
├── security_contract_binding.rs
├── security_context_binding.rs
├── decision_enforcement.rs
├── obligation_enforcement.rs
│
├── ingress/
│   ├── mod.rs
│   ├── trusted_header_enforcement.rs
│   ├── request_smuggling_protection.rs
│   ├── malformed_request_protection.rs
│   └── origin_validation.rs
│
├── operations/
│   ├── mod.rs
│   ├── transaction_security_binding.rs
│   ├── monetary_security_binding.rs
│   ├── ledger_security_binding.rs
│   ├── document_security_binding.rs
│   └── export_security_binding.rs
│
├── evidence/
│   ├── mod.rs
│   ├── security_decision_evidence.rs
│   ├── authority_evidence.rs
│   ├── obligation_evidence.rs
│   └── audit_evidence_binding.rs
│
└── incidents/
    ├── mod.rs
    ├── incident_reporting_binding.rs
    ├── quarantine_binding.rs
    └── security_recovery_binding.rs
```

### 25\. Zero-trust request lifecycle

Receive network requestTreat incoming data as untrusted

Validate ingress and protocolEstablish trusted connection provenance

Authenticate actorVerify identity evidence

Resolve authoritative scopeBook, organisation and resource

Evaluate access requirementsSecurity, RBAC, ABAC and delegation

Enforce obligationsApproval, step-up and disclosure requirements

Invoke ApplicationRevalidate protected invariants at commitment

Return authorised responsePreserve outcome and security evidence

### 26\. Mandatory security corrections

Production deployment shall require:

* Removal of insecure production signing-secret fallbacks.

* Explicit authentication of gateway-injected identity.

* Exact route security classification rather than broad prefix exemptions.

* Authoritative scope extractors for protected handlers.

* WebSocket authentication and channel authorization.

* Revocation enforcement for long-lived connections.

* Secure outbound communication.

* Resource-level and field-level disclosure enforcement.

* Revalidation of protected financial operations at their authoritative transaction boundaries.

* Independent protection when the gateway is absent.

The Security crate remains the policy authority. The API server is an enforcement point.

### 27\. Entitlements

```text
src/entitlements/
├── mod.rs
├── entitlement_context.rs
├── entitlement_binding.rs
├── capability_entitlement.rs
├── book_entitlement.rs
├── entitlement_enforcement.rs
├── entitlement_outcome.rs
└── entitlement_verification.rs
```

No subscription prices or commercial tier definitions shall be hardcoded here.

Adding a Book type or changing a subscription must not require rewriting the API server.

### PART VIII — COMPLETE ENDPOINT ARCHITECTURE

### 28\. Endpoint hierarchy

```text
src/endpoints/
├── mod.rs
├── public/
├── identity/
├── organisations/
├── books/
├── access_control/
├── accounting/
├── accounting_standards/
├── ledger/
├── assets/
├── liabilities/
├── equity/
├── ownership/
├── finance/
├── banking/
├── payments/
├── receivables/
├── payables/
├── invoicing/
├── treasury/
├── investment/
├── taxation/
├── payroll/
├── pensions/
├── actuarial/
├── insurance/
├── risk/
├── budgeting/
├── costing/
├── reporting/
├── analytics/
├── consolidation/
├── catalogue/
├── procurement/
├── sales/
├── inventory/
├── manufacturing/
├── transport/
├── logistics/
├── contracts/
├── projects/
├── services/
├── property/
├── environmental/
├── nonprofit/
├── partnerships/
├── governance/
├── compliance/
├── audit/
├── data/
├── documents/
├── multimodal/
├── intelligence/
├── calculations/
├── automation/
├── workflow/
├── events/
├── notifications/
├── alerts/
├── webhooks/
├── integrations/
├── synchronization/
├── monetization/
├── administration/
└── federation/
```

This is the target capability hierarchy, not a claim that all these domains or endpoints currently exist.

Each endpoint must be backed by an actual authoritative capability before it is advertised as available.

### 29\. Public endpoints

```text
src/endpoints/public/
├── mod.rs
├── health.rs
├── readiness.rs
├── version.rs
├── public_capabilities.rs
└── public_metadata.rs
```

Public endpoints must disclose only information appropriate for unauthenticated consumers.

### 30\. Identity endpoints

```text
src/endpoints/identity/
├── mod.rs
├── routes.rs
│
├── accounts/
│   ├── mod.rs
│   ├── register.rs
│   ├── profile.rs
│   ├── update_profile.rs
│   └── account_lifecycle.rs
│
├── authentication/
│   ├── mod.rs
│   ├── sign_in.rs
│   ├── sign_out.rs
│   ├── refresh.rs
│   ├── session_list.rs
│   └── revoke_session.rs
│
├── passwords/
│   ├── mod.rs
│   ├── change_password.rs
│   ├── request_reset.rs
│   └── complete_reset.rs
│
├── mfa/
│   ├── mod.rs
│   ├── enrol.rs
│   ├── verify.rs
│   ├── disable.rs
│   └── recovery.rs
│
└── devices/
    ├── mod.rs
    ├── register_device.rs
    ├── list_devices.rs
    ├── revoke_device.rs
    └── public_key_binding.rs
```

The existing 82 KB `identity.rs` shall be decomposed.

Reusable session, token, credential and account lifecycle logic shall migrate to the authoritative Identity or Application component rather than merely being rearranged inside the server.

### 31\. Organisation endpoints

```text
src/endpoints/organisations/
├── mod.rs
├── routes.rs
├── create.rs
├── retrieve.rs
├── update.rs
├── list.rs
├── configuration.rs
│
├── membership/
│   ├── mod.rs
│   ├── members.rs
│   ├── invitations.rs
│   ├── accept_invitation.rs
│   ├── change_membership.rs
│   └── remove_member.rs
│
└── governance/
    ├── mod.rs
    ├── ownership.rs
    ├── delegation.rs
    └── organisation_books.rs
```

### 32\. Books endpoints

```text
src/endpoints/books/
├── mod.rs
├── routes.rs
├── create.rs
├── open.rs
├── retrieve.rs
├── update.rs
├── list.rs
├── archive.rs
├── configuration.rs
├── capabilities.rs
│
├── membership/
│   ├── mod.rs
│   ├── invitations.rs
│   ├── accept_invitation.rs
│   ├── members.rs
│   └── membership_changes.rs
│
├── portability/
│   ├── mod.rs
│   ├── import.rs
│   ├── export.rs
│   ├── backup.rs
│   ├── restore.rs
│   └── verify_container.rs
│
└── synchronization/
    ├── mod.rs
    ├── status.rs
    ├── checkpoint.rs
    └── synchronization_request.rs
```

Book-specific configuration and portable encrypted container formats shall remain with their authoritative owner.

### 33\. Access-control endpoints

```text
src/endpoints/access_control/
├── mod.rs
├── routes.rs
├── roles.rs
├── permissions.rs
├── attributes.rs
├── policies.rs
├── assignments.rs
├── delegations.rs
├── approvals.rs
├── access_review.rs
└── effective_access.rs
```

These endpoints shall not implement their own RBAC or ABAC evaluation.

### PART IX — ACCOUNTING AND LEDGER ENDPOINTS

### 34\. Accounting

```text
src/endpoints/accounting/
├── mod.rs
├── routes.rs
│
├── accounts/
│   ├── mod.rs
│   ├── create.rs
│   ├── retrieve.rs
│   ├── update.rs
│   ├── list.rs
│   ├── archive.rs
│   ├── chart_of_accounts.rs
│   └── account_activity.rs
│
├── journals/
│   ├── mod.rs
│   ├── prepare.rs
│   ├── validate.rs
│   ├── submit.rs
│   ├── retrieve.rs
│   ├── list.rs
│   ├── reverse.rs
│   └── commitment_status.rs
│
├── bookkeeping/
│   ├── mod.rs
│   ├── receipt_voucher.rs
│   ├── payment_voucher.rs
│   ├── journal_voucher.rs
│   ├── contra_voucher.rs
│   └── transfer_voucher.rs
│
├── recognition/
│   ├── mod.rs
│   ├── opening_balances.rs
│   ├── accruals.rs
│   ├── prepayments.rs
│   ├── expenses.rs
│   ├── revenue.rs
│   ├── depreciation.rs
│   ├── doubtful_debts.rs
│   ├── bad_debts.rs
│   └── provisions.rs
│
├── adjustments/
│   ├── mod.rs
│   ├── corrections.rs
│   ├── reclassification.rs
│   ├── stock_adjustments.rs
│   ├── foreign_exchange_revaluation.rs
│   └── foreign_exchange_settlement.rs
│
├── reconciliation/
│   ├── mod.rs
│   ├── bank_reconciliation.rs
│   ├── account_reconciliation.rs
│   ├── receivable_reconciliation.rs
│   └── payable_reconciliation.rs
│
├── subsidiary_journals/
│   ├── mod.rs
│   ├── sales_journal.rs
│   ├── purchases_journal.rs
│   ├── receipts_journal.rs
│   ├── payments_journal.rs
│   └── general_journal.rs
│
├── periods/
│   ├── mod.rs
│   ├── list.rs
│   ├── status.rs
│   ├── closing_eligibility.rs
│   ├── close.rs
│   ├── reopen.rs
│   └── year_end.rs
│
├── taxation/
│   ├── mod.rs
│   ├── tax_operations.rs
│   ├── tax_ledger.rs
│   └── tax_reconciliation.rs
│
└── configuration/
    ├── mod.rs
    ├── accounting_policy.rs
    ├── currencies.rs
    ├── measures.rs
    ├── dimensions.rs
    └── accounting_calendar.rs
```

The existing `accounting_book.rs` shall be migrated into these responsibility-based modules.

### 35\. Accounting standards

```text
src/endpoints/accounting_standards/
├── mod.rs
├── routes.rs
├── catalogue.rs
├── standard_details.rs
├── comparison.rs
├── categories.rs
├── requirements.rs
├── disclosure_requirements.rs
├── measurement_guidance.rs
├── configuration.rs
├── policy_mapping.rs
└── compliance_assessment.rs
```

IFRS, IPSAS, national standards and accounting principles must remain with their authoritative accounting and standards components.

The API server must not maintain a second standards catalogue.

### 36\. Ledger

```text
src/endpoints/ledger/
├── mod.rs
├── routes.rs
│
├── queries/
│   ├── mod.rs
│   ├── journal_entries.rs
│   ├── journal_entry.rs
│   ├── general_ledger.rs
│   ├── account_balance.rs
│   ├── account_activity.rs
│   ├── trial_balance.rs
│   └── historical_balance.rs
│
├── verification/
│   ├── mod.rs
│   ├── commitment_status.rs
│   ├── integrity_status.rs
│   ├── verification_request.rs
│   └── verification_evidence.rs
│
└── export/
    ├── mod.rs
    ├── journal_export.rs
    ├── ledger_export.rs
    └── verification_export.rs
```

There shall be no generic endpoint for inserting, editing or deleting committed ledger records.

### 37\. Financial transaction lifecycle

Client submits transactionCanonical payload and stable operation identity

API validates and authorisesVerified identity, scope and authority

Application coordinatesAuthoritative business use case

Accounting determines treatmentRecognition and measurement

Ledger Core validatesFinancial invariants and posting rules

Database establishes durabilityAuthoritative atomic commitment

Ledger Services exposes resultsConsistent balances and reports

API returns commitment receiptVerified outcome rather than attempted success

### 38\. Continuous financial reporting

The API server shall expose financial statements without requiring users to wait for monthly or annual closing.

Supported reporting semantics shall include:

| Query type             | Required behaviour                                  |
| ---------------------- | --------------------------------------------------- |
| Current position       | Latest authoritative committed state                |
| Historical position    | State as of an authorised checkpoint                |
| Period activity        | Transactions within the requested interval          |
| Comparative reporting  | Comparable authoritative periods                    |
| Provisional reporting  | Explicitly identified incomplete information        |
| Forecast reporting     | Clearly distinguished from actual financial results |
| Consolidated reporting | Authoritative consolidation scope and checkpoint    |

Period closing controls posting eligibility. It must not be a prerequisite for viewing financial information.

### PART X — FINANCIAL DOMAIN ENDPOINTS

### 39\. Assets

```text
src/endpoints/assets/
├── mod.rs
├── routes.rs
├── register.rs
├── acquisition.rs
├── classification.rs
├── custody.rs
├── transfers.rs
├── depreciation.rs
├── amortisation.rs
├── impairment.rs
├── revaluation.rs
├── biological_assets.rs
├── intangible_assets.rs
├── maintenance.rs
├── disposal.rs
├── reconciliation.rs
└── reports.rs
```

### 40\. Liabilities, equity and ownership

```text
src/endpoints/liabilities/
├── mod.rs
├── routes.rs
├── obligations.rs
├── provisions.rs
├── measurement.rs
├── settlement_evidence.rs
├── reconciliation.rs
└── reports.rs

src/endpoints/equity/
├── mod.rs
├── routes.rs
├── capital.rs
├── reserves.rs
├── retained_earnings.rs
├── distributions.rs
├── equity_changes.rs
└── reports.rs

src/endpoints/ownership/
├── mod.rs
├── routes.rs
├── ownership_register.rs
├── ownership_changes.rs
├── beneficial_ownership.rs
├── ownership_evidence.rs
└── reports.rs
```

### 41\. Finance and investment

```text
src/endpoints/finance/
├── mod.rs
├── routes.rs
├── financial_planning.rs
├── personal_finance.rs
├── financing.rs
├── financial_analysis.rs
├── investment_appraisal.rs
├── trade_finance.rs
├── decision_analysis.rs
└── reports.rs

src/endpoints/investment/
├── mod.rs
├── routes.rs
├── portfolios.rs
├── instruments.rs
├── holdings.rs
├── valuation.rs
├── investment_income.rs
├── performance.rs
├── impairment.rs
└── reports.rs
```

### 42\. Banking

```text
src/endpoints/banking/
├── mod.rs
├── routes.rs
├── bank_accounts.rs
├── bank_relationships.rs
├── statements.rs
├── transactions.rs
├── reconciliation.rs
│
└── bank_feed/
    ├── mod.rs
    ├── routes.rs
    ├── connections.rs
    ├── classification_rules.rs
    ├── transactions.rs
    ├── synchronization.rs
    ├── statistics.rs
    └── reconciliation.rs
```

The existing `service_bank_feed.rs` shall be preserved through compatible route bindings.

### 43\. Payments

```text
src/endpoints/payments/
├── mod.rs
├── routes.rs
├── payment_observations.rs
├── payment_evidence.rs
├── payment_confirmation.rs
├── allocation.rs
├── receipts.rs
├── cash_collection.rs
├── pos_records.rs
└── reconciliation.rs
```

Vimbai shall expose payment recording and reconciliation capabilities without introducing custody or independent money-transfer services.

### 44\. Receivables and payables

```text
src/endpoints/receivables/
├── mod.rs
├── routes.rs
├── customers.rs
├── balances.rs
├── ageing.rs
├── allocations.rs
├── impairment.rs
├── statements.rs
└── reconciliation.rs

src/endpoints/payables/
├── mod.rs
├── routes.rs
├── suppliers.rs
├── obligations.rs
├── balances.rs
├── ageing.rs
├── allocations.rs
├── statements.rs
└── reconciliation.rs
```

### 45\. Invoicing

```text
src/endpoints/invoicing/
├── mod.rs
├── routes.rs
├── quotations.rs
├── estimates.rs
├── proforma.rs
├── invoices.rs
├── recurring_invoices.rs
├── credit_notes.rs
├── debit_notes.rs
├── invoice_delivery.rs
├── invoice_status.rs
└── reconciliation.rs
```

### 46\. Treasury

```text
src/endpoints/treasury/
├── mod.rs
├── routes.rs
├── cash_management.rs
├── cash_position.rs
├── cash_optimization.rs
├── liquidity.rs
├── debt_management.rs
├── foreign_exchange.rs
├── petty_cash.rs
├── treasury_policy.rs
├── treasury_risk.rs
├── treasury_compliance.rs
├── sovereign_treasury.rs
├── treasury_analytics.rs
├── treasury_reporting.rs
└── reconciliation.rs
```

### 47\. Taxation

```text
src/endpoints/taxation/
├── mod.rs
├── routes.rs
├── registrations.rs
├── jurisdictions.rs
├── tax_configuration.rs
├── calculations.rs
├── returns.rs
├── declarations.rs
├── assessments.rs
├── withholding.rs
├── indirect_tax.rs
├── customs_tax.rs
├── submission.rs
├── payment_evidence.rs
└── reconciliation.rs
```

### 48\. Payroll and pensions

```text
src/endpoints/payroll/
├── mod.rs
├── routes.rs
├── employees.rs
├── compensation.rs
├── attendance.rs
├── timesheets.rs
├── earnings.rs
├── deductions.rs
├── benefits.rs
├── payroll_preparation.rs
├── payroll_review.rs
├── payroll_approval.rs
├── payroll_commitment.rs
├── payslips.rs
├── statutory_reports.rs
└── reconciliation.rs

src/endpoints/pensions/
├── mod.rs
├── routes.rs
├── schemes.rs
├── participants.rs
├── contributions.rs
├── benefits.rs
├── funding.rs
├── valuations.rs
├── statements.rs
└── reconciliation.rs
```

### 49\. Insurance

```text
src/endpoints/insurance/
├── mod.rs
├── routes.rs
├── proposals.rs
├── quotations.rs
├── policies.rs
├── coverage.rs
├── endorsements.rs
├── premiums.rs
├── claims.rs
├── settlement_evidence.rs
├── reserves.rs
├── reinsurance.rs
├── insurance_reporting.rs
└── reconciliation.rs
```

### 50\. Actuarial

```text
src/endpoints/actuarial/
├── mod.rs
├── routes.rs
│
├── models/
│   ├── mod.rs
│   ├── model_catalogue.rs
│   ├── model_reference.rs
│   └── model_revision.rs
│
├── assumptions/
│   ├── mod.rs
│   ├── mortality.rs
│   ├── longevity.rs
│   ├── morbidity.rs
│   ├── discount_rates.rs
│   └── assumption_sets.rs
│
├── valuations/
│   ├── mod.rs
│   ├── insurance_valuation.rs
│   ├── pension_valuation.rs
│   ├── reserve_valuation.rs
│   └── liability_valuation.rs
│
├── analysis/
│   ├── mod.rs
│   ├── probability_analysis.rs
│   ├── sensitivity_analysis.rs
│   ├── stress_testing.rs
│   └── scenario_analysis.rs
│
└── reporting/
    ├── mod.rs
    ├── valuation_reports.rs
    ├── assumption_reports.rs
    └── funding_reports.rs
```

The API server shall not implement actuarial mathematics or own mortality tables.

These endpoints shall invoke the applicable authoritative actuarial and calculation capabilities.

### 51\. Risk

```text
src/endpoints/risk/
├── mod.rs
├── routes.rs
├── risk_register.rs
├── assessments.rs
├── exposures.rs
├── market_risk.rs
├── credit_risk.rs
├── liquidity_risk.rs
├── operational_risk.rs
├── sensitivity_analysis.rs
├── stress_testing.rs
├── control_assessment.rs
└── reports.rs
```

### 52\. Budgeting

```text
src/endpoints/budgeting/
├── mod.rs
├── routes.rs
├── budget_register.rs
├── master_budget.rs
├── cash_budget.rs
├── capital_budget.rs
├── operating_budget.rs
├── activity_based_budget.rs
├── zero_based_budget.rs
├── flexible_budget.rs
├── appropriation_control.rs
├── rolling_forecast.rs
├── scenario_analysis.rs
├── sensitivity_analysis.rs
├── variance_analysis.rs
└── reports.rs
```

### 53\. Costing

```text
src/endpoints/costing/
├── mod.rs
├── routes.rs
├── cost_centres.rs
├── cost_objects.rs
├── cost_allocations.rs
├── absorption_costing.rs
├── marginal_costing.rs
├── activity_based_costing.rs
├── job_costing.rs
├── process_costing.rs
├── standard_costing.rs
├── target_costing.rs
├── lifecycle_costing.rs
├── overhead_apportionment.rs
├── cost_volume_profit.rs
├── variance_analysis.rs
└── reports.rs
```

### 54\. Reporting and analytics

```text
src/endpoints/reporting/
├── mod.rs
├── routes.rs
│
├── financial/
│   ├── mod.rs
│   ├── financial_position.rs
│   ├── income_statement.rs
│   ├── comprehensive_income.rs
│   ├── cash_flow.rs
│   ├── changes_in_equity.rs
│   ├── disclosures.rs
│   └── trial_balance.rs
│
├── management/
│   ├── mod.rs
│   ├── management_accounts.rs
│   ├── segment_reporting.rs
│   ├── performance_reporting.rs
│   └── operational_reporting.rs
│
└── delivery/
    ├── mod.rs
    ├── report_generation.rs
    ├── report_export.rs
    └── report_distribution.rs

src/endpoints/analytics/
├── mod.rs
├── routes.rs
├── financial_ratios.rs
├── benchmarking.rs
├── trends.rs
├── performance_measures.rs
├── comparative_analysis.rs
├── scenario_analysis.rs
└── dashboards.rs
```

### 55\. Consolidation

```text
src/endpoints/consolidation/
├── mod.rs
├── routes.rs
├── consolidation_scope.rs
├── group_structure.rs
├── currency_translation.rs
├── intercompany_matching.rs
├── eliminations.rs
├── noncontrolling_interests.rs
├── consolidation_operations.rs
└── consolidated_reports.rs
```

### PART XI — COMMERCIAL AND OPERATIONAL ENDPOINTS

### 56\. Catalogue

```text
src/endpoints/catalogue/
├── mod.rs
├── routes.rs
├── items.rs
├── products.rs
├── services.rs
├── classifications.rs
├── variants.rs
├── units.rs
├── prices.rs
├── price_lists.rs
├── revisions.rs
├── import.rs
├── export.rs
└── search.rs
```

The API server shall not hardcode which products or services users may sell.

### 57\. Procurement

```text
src/endpoints/procurement/
├── mod.rs
├── routes.rs
├── requisitions.rs
├── requests_for_quotation.rs
├── supplier_quotations.rs
├── quotation_comparison.rs
├── tenders.rs
├── purchase_orders.rs
├── purchase_agreements.rs
├── goods_receipts.rs
├── service_receipts.rs
├── supplier_invoices.rs
├── matching.rs
├── purchase_returns.rs
└── reconciliation.rs
```

### 58\. Sales

```text
src/endpoints/sales/
├── mod.rs
├── routes.rs
├── quotations.rs
├── sales_orders.rs
├── order_acceptance.rs
├── fulfilment.rs
├── deliveries.rs
├── customer_returns.rs
├── sales_register.rs
└── reconciliation.rs
```

### 59\. Inventory

```text
src/endpoints/inventory/
├── mod.rs
├── routes.rs
│
├── stock/
│   ├── mod.rs
│   ├── balances.rs
│   ├── availability.rs
│   ├── movements.rs
│   ├── reservations.rs
│   └── allocations.rs
│
├── warehouses/
│   ├── mod.rs
│   ├── warehouses.rs
│   ├── locations.rs
│   ├── receiving.rs
│   ├── putaway.rs
│   ├── picking.rs
│   ├── packing.rs
│   └── dispatch.rs
│
├── transfers/
│   ├── mod.rs
│   ├── transfer_orders.rs
│   ├── transfer_dispatch.rs
│   ├── transfer_receipt.rs
│   └── in_transit.rs
│
├── traceability/
│   ├── mod.rs
│   ├── batches.rs
│   ├── serials.rs
│   ├── expiry.rs
│   ├── genealogy.rs
│   └── custody.rs
│
├── quality/
│   ├── mod.rs
│   ├── inspections.rs
│   ├── quarantine.rs
│   ├── defects.rs
│   ├── recalls.rs
│   └── release.rs
│
├── control/
│   ├── mod.rs
│   ├── stocktakes.rs
│   ├── cycle_counts.rs
│   ├── adjustments.rs
│   ├── losses.rs
│   └── disposal.rs
│
├── valuation/
│   ├── mod.rs
│   ├── valuation_reports.rs
│   ├── cost_layers.rs
│   ├── landed_cost.rs
│   ├── net_realisable_value.rs
│   └── write_downs.rs
│
└── planning/
    ├── mod.rs
    ├── replenishment.rs
    ├── demand_forecast.rs
    ├── material_requirements.rs
    └── capacity.rs
```

Physical stock movement, custody and valuation shall remain authoritative in the relevant domain and Accounting components.

### 60\. Manufacturing

```text
src/endpoints/manufacturing/
├── mod.rs
├── routes.rs
├── bills_of_materials.rs
├── production_orders.rs
├── work_orders.rs
├── material_requirements.rs
├── material_reservations.rs
├── material_issues.rs
├── material_returns.rs
├── production_output.rs
├── work_in_progress.rs
├── finished_goods.rs
├── joint_products.rs
├── byproducts.rs
├── scrap.rs
├── production_costs.rs
└── reconciliation.rs
```

### 61\. Transport

```text
src/endpoints/transport/
├── mod.rs
├── routes.rs
│
├── operators/
│   ├── mod.rs
│   ├── operators.rs
│   ├── capabilities.rs
│   └── operating_authority.rs
│
├── fleet/
│   ├── mod.rs
│   ├── vehicles.rs
│   ├── assignments.rs
│   ├── availability.rs
│   └── utilization.rs
│
├── network/
│   ├── mod.rs
│   ├── routes.rs
│   ├── stops.rs
│   ├── terminals.rs
│   └── schedules.rs
│
├── operations/
│   ├── mod.rs
│   ├── trips.rs
│   ├── dispatch.rs
│   ├── trip_progress.rs
│   ├── trip_completion.rs
│   └── disruptions.rs
│
├── passengers/
│   ├── mod.rs
│   ├── reservations.rs
│   ├── tickets.rs
│   ├── ticket_validation.rs
│   ├── passenger_manifests.rs
│   ├── capacity.rs
│   └── fares.rs
│
├── freight/
│   ├── mod.rs
│   ├── freight_orders.rs
│   ├── cargo.rs
│   ├── manifests.rs
│   ├── custody.rs
│   └── proof_of_delivery.rs
│
├── personnel/
│   ├── mod.rs
│   ├── drivers.rs
│   ├── crew.rs
│   ├── duties.rs
│   └── qualifications.rs
│
├── maintenance/
│   ├── mod.rs
│   ├── inspections.rs
│   ├── maintenance_requests.rs
│   ├── maintenance_records.rs
│   └── return_to_service.rs
│
├── energy/
│   ├── mod.rs
│   ├── fuel.rs
│   ├── charging.rs
│   ├── consumption.rs
│   └── energy_reconciliation.rs
│
├── tracking/
│   ├── mod.rs
│   ├── observations.rs
│   ├── telematics.rs
│   ├── location.rs
│   └── tracking_stream.rs
│
└── financial/
    ├── mod.rs
    ├── fare_collection.rs
    ├── remittance.rs
    ├── transport_costs.rs
    ├── transport_invoicing.rs
    └── reconciliation.rs
```

Transport endpoints shall support administrative, operational and financial operations without becoming safety-critical vehicle-control interfaces.

### 62\. Logistics and trade

```text
src/endpoints/logistics/
├── mod.rs
├── routes.rs
├── shipments.rs
├── shipment_legs.rs
├── consignments.rs
├── manifests.rs
├── containers.rs
├── custody_transfers.rs
├── delivery_windows.rs
├── proof_of_delivery.rs
├── customs_documents.rs
├── import_operations.rs
├── export_operations.rs
├── freight_costs.rs
└── reconciliation.rs
```

### 63\. Contracts, projects, services and property

```text
src/endpoints/contracts/
├── mod.rs
├── routes.rs
├── agreements.rs
├── obligations.rs
├── amendments.rs
├── renewals.rs
├── termination.rs
└── performance.rs

src/endpoints/projects/
├── mod.rs
├── routes.rs
├── projects.rs
├── milestones.rs
├── resources.rs
├── timesheets.rs
├── progress.rs
├── costs.rs
└── reports.rs

src/endpoints/services/
├── mod.rs
├── routes.rs
├── service_orders.rs
├── service_delivery.rs
├── service_completion.rs
├── recurring_services.rs
└── reconciliation.rs

src/endpoints/property/
├── mod.rs
├── routes.rs
├── property_register.rs
├── leases.rs
├── rentals.rs
├── inspections.rs
├── valuations.rs
└── reports.rs
```

### 64\. Environmental

```text
src/endpoints/environmental/
├── mod.rs
├── routes.rs
├── activity_records.rs
├── resource_consumption.rs
├── emissions.rs
├── waste.rs
├── environmental_costs.rs
├── sustainability_reports.rs
└── disclosures.rs
```

### PART XII — ORGANISATIONAL ENDPOINTS

### 65\. Nonprofit and community

```text
src/endpoints/nonprofit/
├── mod.rs
├── routes.rs
├── donations.rs
├── grants.rs
├── restricted_funds.rs
├── programmes.rs
├── beneficiaries.rs
├── memberships.rs
├── contributions.rs
├── donor_reports.rs
└── financial_reports.rs
```

### 66\. Partnerships and governance

```text
src/endpoints/partnerships/
├── mod.rs
├── routes.rs
├── agreements.rs
├── partners.rs
├── contributions.rs
├── partnership_changes.rs
├── revaluation.rs
├── dissolution.rs
└── reports.rs

src/endpoints/governance/
├── mod.rs
├── routes.rs
├── governing_documents.rs
├── resolutions.rs
├── meetings.rs
├── appointments.rs
├── delegations.rs
├── governance_policies.rs
└── governance_reports.rs
```

### 67\. Compliance

```text
src/endpoints/compliance/
├── mod.rs
├── routes.rs
├── requirements.rs
├── obligations.rs
├── assessments.rs
├── evidence.rs
├── regulatory_submissions.rs
├── remediation.rs
└── reports.rs
```

### 68\. Audit

```text
src/endpoints/audit/
├── mod.rs
├── routes.rs
├── audit_plans.rs
├── audit_programmes.rs
├── working_papers.rs
├── evidence.rs
├── confirmations.rs
├── findings.rs
├── corrective_actions.rs
├── integrity_verification.rs
└── reports.rs
```

### 69\. Data

```text
src/endpoints/data/
├── mod.rs
├── routes.rs
├── datasets.rs
├── imports.rs
├── exports.rs
├── mapping.rs
├── validation.rs
├── data_quality.rs
├── migration.rs
├── reconciliation.rs
└── portability.rs
```

The API server shall expose migration and import operations without independently transforming accounting meaning or replaying historical postings.

### PART XIII — UNIVERSAL DOCUMENT API

### 70\. Document endpoints

```text
src/endpoints/documents/
├── mod.rs
├── routes.rs
│
├── lifecycle/
│   ├── mod.rs
│   ├── create.rs
│   ├── retrieve.rs
│   ├── update.rs
│   ├── list.rs
│   ├── archive.rs
│   └── lifecycle_status.rs
│
├── definitions/
│   ├── mod.rs
│   ├── document_types.rs
│   ├── templates.rs
│   ├── custom_fields.rs
│   ├── numbering.rs
│   └── schema_discovery.rs
│
├── content/
│   ├── mod.rs
│   ├── upload.rs
│   ├── download.rs
│   ├── attachments.rs
│   ├── previews.rs
│   └── content_stream.rs
│
├── processing/
│   ├── mod.rs
│   ├── classify.rs
│   ├── extract.rs
│   ├── validate.rs
│   ├── review.rs
│   ├── approve.rs
│   ├── issue.rs
│   └── process_business_operation.rs
│
├── evidence/
│   ├── mod.rs
│   ├── signatures.rs
│   ├── verification.rs
│   ├── hashes.rs
│   ├── provenance.rs
│   └── commitment_evidence.rs
│
├── revisions/
│   ├── mod.rs
│   ├── revisions.rs
│   ├── compare.rs
│   ├── supersede.rs
│   └── amendment.rs
│
├── relationships/
│   ├── mod.rs
│   ├── related_documents.rs
│   ├── business_references.rs
│   ├── financial_references.rs
│   └── relationship_graph.rs
│
├── distribution/
│   ├── mod.rs
│   ├── share.rs
│   ├── distribute.rs
│   ├── delivery_status.rs
│   └── revoke_access.rs
│
└── governance/
    ├── mod.rs
    ├── retention.rs
    ├── legal_hold.rs
    ├── disclosure.rs
    ├── redaction.rs
    └── access_history.rs
```

### 71\. Document transport bindings

```text
src/documents/
├── mod.rs
├── document_context.rs
├── document_reference_binding.rs
├── document_type_binding.rs
├── template_binding.rs
├── revision_binding.rs
├── content_binding.rs
├── extraction_binding.rs
├── signature_binding.rs
├── financial_effect_binding.rs
├── document_receipt_binding.rs
├── rendering_binding.rs
├── disclosure_binding.rs
└── document_verification.rs
```

The API server shall expose all document families previously discussed, using the same extensible document lifecycle.

It shall not implement hundreds of independent document engines.

### 72\. Sales and commercial documents

```text
Quotation
Estimate
Pro forma invoice
Sales order
Order confirmation
Sales agreement
Service agreement
Sales invoice
Commercial invoice
Tax invoice
Cash sale receipt
Payment receipt
Credit note
Debit note
Delivery note
Customer return note
Refund confirmation
Sales register
Customer statement
Sales reconciliation report
```

### 73\. Procurement documents

```text
Purchase requisition
Purchase request
Request for quotation
Request for proposal
Invitation to tender
Supplier quotation
Tender submission
Quotation comparison
Supplier evaluation
Purchase order
Purchase agreement
Supplier delivery note
Advance shipping notice
Expected receipt
Goods received note
Material receipt note
Service receipt certificate
Receiving inspection
Rejection note
Short delivery report
Excess delivery report
Purchase return note
Supplier invoice
Supplier credit note
Two-way matching report
Three-way matching report
Payment authorisation record
Procurement reconciliation report
```

### 74\. Accounting documents

```text
General journal
Journal voucher
Receipt voucher
Payment voucher
Adjustment voucher
Contra voucher
Transfer voucher
Opening balance statement
Accrual schedule
Prepayment schedule
Reclassification document
Correction document
Reversal document
Account reconciliation
General ledger report
Subsidiary ledger report
Trial balance
Adjusted trial balance
Period closing evidence
```

### 75\. Financial reporting documents

```text
Statement of financial position
Income statement
Statement of comprehensive income
Cash flow statement
Statement of changes in equity
Notes to financial statements
Consolidated financial statements
Segment report
Management accounts
Comparative financial report
Interim financial report
Annual financial report
Financial performance report
Financial ratio report
```

### 76\. Inventory and warehouse documents

```text
Inventory register
Stock register
Stock card
Bin card
Warehouse register
Storage location register
Warehouse location map
Stock movement report
Stock balance statement
Stock availability statement
Inventory position statement
Putaway instruction
Putaway confirmation
Storage assignment
Storage occupancy report
Stock ageing report
Stock reservation
Stock allocation
Backorder record
Pick list
Pick ticket
Picking confirmation
Packing list
Packing confirmation
Goods issue note
Dispatch note
```

### 77\. Inventory transfer documents

```text
Transfer requisition
Stock transfer order
Stock transfer note
Interwarehouse transfer
Interbranch transfer
Transfer dispatch note
Transfer receipt note
In-transit inventory report
Transfer discrepancy report
Transfer reconciliation
```

### 78\. Inventory counting and adjustment documents

```text
Stocktake plan
Full inventory count sheet
Cycle count sheet
Blind count sheet
Recount sheet
Count verification
Count discrepancy report
Stock adjustment request
Stock adjustment note
Inventory reconciliation
Batch reconciliation
Serial reconciliation
Inventory loss report
Shrinkage report
Unresolved inventory discrepancy
```

### 79\. Inventory quality and traceability documents

```text
Quality inspection checklist
Receiving quality report
Certificate of analysis
Certificate of conformity
Batch register
Lot register
Serial number register
Batch genealogy report
Traceability report
Stock condition report
Quarantine notice
Quarantine release
Nonconformance report
Defect report
Recall notice
Recall stock report
Recall reconciliation
Expiry report
Cold-chain log
Temperature excursion report
```

### 80\. Inventory ownership and custody documents

```text
Consignment agreement
Consignment stock register
Consignment receipt
Consignment consumption report
Consignment return
Customer-owned stock register
Supplier-owned stock register
Custody receipt
Custody handover
Warehouse receipt
Container contents record
Reusable packaging issue
Reusable packaging return
```

### 81\. Inventory valuation documents

```text
Inventory valuation statement
FIFO valuation report
Weighted-average valuation report
Specific identification valuation
Cost layer report
Cost of goods sold report
Landed cost statement
Inventory cost reconciliation
Net realisable value assessment
Inventory write-down evidence
Inventory write-down reversal
Gross profit report
Inventory turnover report
Financial control reconciliation
```

### 82\. Inventory loss and environmental documents

```text
Damage report
Spoilage report
Expiry disposal report
Disposal request
Disposal note
Destruction certificate
Waste transfer note
Recycling record
Salvage record
Material recovery report
Insurance evidence
Inventory insurance claim
Environmental consumption report
Waste and emissions report
```

### 83\. Inventory planning documents

```text
Inventory plan
Replenishment request
Reorder report
Material requirement plan
Stock shortage report
Expected stock report
Demand forecast
Safety stock analysis
Inventory optimisation report
Storage capacity report
```

### 84\. Manufacturing documents

```text
Bill of materials
Production order
Work order
Material requisition
Material reservation
Material issue note
Material return note
Material consumption report
Work-in-progress report
Finished goods receipt
Production output report
Joint product report
Byproduct report
Scrap report
Assembly record
Disassembly record
Repackaging record
Production cost statement
Production variance report
```

### 85\. Human resources and payroll documents

```text
Employment contract
Employee registration
Personnel record
Attendance register
Timesheet
Overtime record
Leave request
Leave approval
Training record
Performance record
Employment amendment
Disciplinary record
Termination record
Employment certificate
Payroll register
Payslip
Earnings statement
Deduction schedule
Overtime statement
Benefits statement
Pension contribution statement
Statutory contribution report
Payroll approval
Payroll reconciliation
Payroll payment confirmation
Employee loan schedule
```

### 86\. Legal and contractual documents

```text
Contract
Agreement
Memorandum of understanding
Lease agreement
Guarantee
Indemnity
Licence agreement
Confidentiality agreement
Contract amendment
Contract renewal
Contract termination
Legal notice
Obligation register
Contract performance report
```

### 87\. Governance documents

```text
Constitution
Articles of association
Trust deed
Board resolution
Shareholder resolution
Meeting agenda
Meeting minutes
Membership register
Ownership register
Beneficial ownership record
Delegation of authority
Appointment document
Governance policy
Conflict of interest declaration
```

### 88\. Taxation and statutory documents

```text
Tax invoice
Tax return
Tax assessment
Tax declaration
Tax registration certificate
Tax clearance certificate
Withholding tax certificate
VAT statement
Income tax computation
Corporate tax computation
Customs duty assessment
Statutory contribution return
Tax reconciliation
Tax payment confirmation
```

### 89\. Banking and treasury documents

```text
Bank statement
Bank reconciliation
Deposit record
Withdrawal record
Transfer confirmation
Payment confirmation
Cash collection report
Cash count sheet
Cash position statement
Cash forecast
Loan agreement
Loan repayment schedule
Debt amortisation schedule
Interest calculation statement
Foreign exchange confirmation
Treasury reconciliation
```

### 90\. Asset and property documents

```text
Asset acquisition document
Asset register
Asset identification record
Asset transfer note
Asset custody record
Asset inspection
Maintenance record
Asset valuation
Depreciation schedule
Amortisation schedule
Impairment assessment
Revaluation report
Lease schedule
Property register
Asset disposal request
Asset disposal record
Asset reconciliation
```

### 91\. Budgeting and planning documents

```text
Budget proposal
Approved budget
Revised budget
Capital budget
Operating budget
Cash budget
Financial forecast
Scenario analysis
Budget allocation
Appropriation record
Budget variance report
Budget performance report
Resource plan
```

### 92\. Transport documents

```text
Transport service order
Passenger ticket
Return ticket
Season ticket
Travel pass
Reservation confirmation
Passenger manifest
Crew manifest
Trip sheet
Trip completion report
Vehicle assignment
Driver duty record
Fuel issue note
Fuel consumption report
Vehicle inspection
Maintenance work order
Roadworthiness evidence
Incident report
Breakdown report
Fare collection report
Driver remittance report
Transport reconciliation
```

### 93\. Freight, logistics and international trade documents

```text
Freight order
Cargo receipt
Consignment note
Waybill
Air waybill
Bill of lading
Freight manifest
Cargo manifest
Container manifest
Packing list
Shipment instruction
Cargo condition report
Custody transfer record
Proof of delivery
Failed delivery report
Customs declaration
Import declaration
Export declaration
Certificate of origin
Import permit
Export permit
Transit document
Freight invoice
Freight reconciliation
```

### 94\. Insurance and actuarial documents

```text
Insurance proposal
Insurance quotation
Insurance policy
Coverage certificate
Policy endorsement
Premium statement
Claim notification
Claim assessment
Claim settlement evidence
Reinsurance agreement
Reinsurance statement
Reserve valuation
Actuarial valuation report
Mortality assumption report
Longevity assumption report
Sensitivity analysis
Insurance liability report
Pension valuation report
Funding assessment
```

### 95\. Audit, risk and compliance documents

```text
Audit plan
Audit programme
Audit working paper
Audit evidence
Audit confirmation
Audit finding
Audit report
Corrective action record
Risk register
Risk assessment
Control assessment
Control testing report
Compliance register
Compliance assessment
Regulatory submission
Incident investigation
Remediation report
```

### 96\. Project documents

```text
Project proposal
Project charter
Project plan
Project budget
Project contract
Resource allocation
Project timesheet
Milestone certificate
Progress certificate
Variation order
Project invoice
Project cost report
Project completion certificate
Project reconciliation
```

### 97\. Government documents

```text
Public budget
Appropriation document
Expenditure authorisation
Public procurement record
Public revenue statement
Grant allocation
Public asset register
Public expenditure report
Government financial statement
Statutory administrative record
```

### 98\. Nonprofit and community documents

```text
Donation receipt
Grant agreement
Grant allocation
Grant expenditure report
Restricted fund statement
Membership registration
Membership contribution
Community meeting minutes
Beneficiary record
Programme expenditure report
Donor report
Community financial statement
```

### 99\. Personal and household documents

```text
Personal receipt
Household bill
Purchase receipt
Rental agreement
Utility statement
Personal loan agreement
Income statement
Household contribution record
Personal asset record
Personal liability record
Insurance document
Personal financial statement
Household financial statement
```

### 100\. General administrative documents

```text
Letter
Memorandum
Notice
Application form
Registration form
Certificate
Declaration
Correspondence
Approval record
Acknowledgement
Administrative report
Custom document
```

### 101\. Universal document processing lifecycle

Create, upload, scan or receive

Authenticate and establish scope

Resolve authoritative document type

Extract and classify information

Validate document and business references

Review and authorise

Invoke applicable business operation

Establish financial commitment where required

Issue, sign or distribute

Return documentary evidence

Archive under applicable retention policy

### 102\. Document API requirements

| Capability           | Authoritative owner                 |
| -------------------- | ----------------------------------- |
| Document types       | Documents and owning domains        |
| Dynamic templates    | Documents                           |
| Custom fields        | Documents and Book configuration    |
| Numbering            | Authoritative document service      |
| OCR+                 | Multimodal                          |
| Classification       | Applicable authoritative component  |
| Signatures           | Security and Documents              |
| Approval             | Workflow and Security               |
| Financial processing | Application and Accounting          |
| Commitment           | Ledger Core                         |
| Rendering            | Documents                           |
| Content persistence  | Database and content infrastructure |
| Delivery             | Notifications and Integrations      |
| Retention            | Documents and Compliance            |
| Synchronisation      | Offline Sync                        |
| API exposure         | API server                          |

Adding a new document type should normally require registering its authoritative definition and operation binding, not redesigning the API server.

### PART XIV — MULTIMODAL, INTELLIGENCE AND AUTOMATION

### 103\. Multimodal and OCR+

```text
src/endpoints/multimodal/
├── mod.rs
├── routes.rs
│
├── capture/
│   ├── mod.rs
│   ├── image_capture.rs
│   ├── document_capture.rs
│   ├── audio_capture.rs
│   ├── video_capture.rs
│   └── stream_capture.rs
│
├── extraction/
│   ├── mod.rs
│   ├── text_extraction.rs
│   ├── table_extraction.rs
│   ├── field_extraction.rs
│   ├── barcode_extraction.rs
│   └── document_extraction.rs
│
├── review/
│   ├── mod.rs
│   ├── extraction_results.rs
│   ├── confidence_binding.rs
│   ├── correction_submission.rs
│   └── approved_extraction.rs
│
└── migration/
    ├── mod.rs
    ├── historical_book_capture.rs
    ├── document_batch_import.rs
    ├── migration_review.rs
    └── migration_status.rs
```

OCR results shall be treated as candidate information, not authoritative financial facts.

### 104\. Intelligence

```text
src/endpoints/intelligence/
├── mod.rs
├── routes.rs
├── analysis.rs
├── recommendations.rs
├── explanations.rs
├── scenario_evaluation.rs
├── evidence.rs
├── recommendation_review.rs
└── approved_operation.rs
```

The API server shall support both deterministic intelligence and optional AI capabilities through authoritative contracts.

Neither intelligence mechanism shall bypass Security, Accounting or Ledger Core.

### 105\. Calculations

```text
src/endpoints/calculations/
├── mod.rs
├── routes.rs
├── calculator_catalogue.rs
├── calculator_descriptor.rs
├── calculator_schema.rs
├── calculation_request.rs
├── calculation_result.rs
├── batch_calculation.rs
├── calculation_stream.rs
└── legacy_calculation.rs
```

The existing `calculators()` registry in `lib.rs` shall be reconciled with Application's calculation surface.

The API server must not implement another mathematical engine.

### 106\. Automation

```text
src/endpoints/automation/
├── mod.rs
├── routes.rs
│
├── rules/
│   ├── mod.rs
│   ├── create.rs
│   ├── retrieve.rs
│   ├── update.rs
│   ├── list.rs
│   ├── enable.rs
│   ├── disable.rs
│   └── archive.rs
│
├── actions/
│   ├── mod.rs
│   ├── action_catalogue.rs
│   ├── action_descriptor.rs
│   ├── parameter_schema.rs
│   └── action_availability.rs
│
├── execution/
│   ├── mod.rs
│   ├── manual_run.rs
│   ├── run_status.rs
│   ├── run_history.rs
│   ├── run_receipts.rs
│   ├── cancel.rs
│   └── recovery_request.rs
│
└── defaults/
    ├── mod.rs
    ├── default_catalogue.rs
    ├── install_defaults.rs
    └── installation_status.rs
```

Automation owns rules and run semantics.

Automation Hands owns executable action binding.

The API server exposes their authorised operations.

### 107\. Workflow

```text
src/endpoints/workflow/
├── mod.rs
├── routes.rs
├── definitions.rs
├── instances.rs
├── transitions.rs
├── tasks.rs
├── approvals.rs
├── assignments.rs
├── workflow_history.rs
└── recovery.rs
```

### PART XV — EVENTS AND COMMUNICATION

### 108\. Events

```text
src/endpoints/events/
├── mod.rs
├── routes.rs
├── event_catalogue.rs
├── event_history.rs
├── subscriptions.rs
├── event_checkpoint.rs
├── event_stream.rs
└── delivery_status.rs
```

### 109\. Notifications and alerts

```text
src/endpoints/notifications/
├── mod.rs
├── routes.rs
├── notification_list.rs
├── notification_preferences.rs
├── read_status.rs
├── delivery_status.rs
└── notification_stream.rs

src/endpoints/alerts/
├── mod.rs
├── routes.rs
├── alert_rules.rs
├── alert_configuration.rs
├── alert_history.rs
├── acknowledgement.rs
└── alert_status.rs
```

The server shall expose user-configured alerts and authoritative operational notifications without introducing unsolicited industry-specific financial watchpoints.

### 110\. Webhooks

```text
src/endpoints/webhooks/
├── mod.rs
├── routes.rs
├── registrations.rs
├── subscriptions.rs
├── verification.rs
├── delivery_history.rs
├── delivery_status.rs
├── retry_request.rs
└── revoke_registration.rs
```

### 111\. Integrations

```text
src/endpoints/integrations/
├── mod.rs
├── routes.rs
├── provider_catalogue.rs
├── connections.rs
├── connection_status.rs
├── authorization_binding.rs
├── import_operations.rs
├── export_operations.rs
├── synchronization.rs
├── external_receipts.rs
└── reconciliation.rs
```

Provider-specific authentication, protocol handling and communication shall remain in Integrations.

### PART XVI — APPLICATION DISPATCH AND EXECUTION

### 112\. Dispatch

```text
src/dispatch/
├── mod.rs
├── operation_dispatcher.rs
├── operation_reference.rs
├── operation_resolution.rs
├── application_invocation.rs
├── operation_context_binding.rs
├── operation_result_binding.rs
└── dispatch_verification.rs
```

Every endpoint should ultimately resolve an authoritative Application operation.

### 113\. Execution

```text
src/execution/
├── mod.rs
├── execution_binding.rs
├── execution_context.rs
├── asynchronous_binding.rs
├── blocking_operation_binding.rs
├── background_operation_binding.rs
├── execution_deadline_binding.rs
├── execution_outcome.rs
└── execution_verification.rs
```

Synchronous database or domain operations must not indefinitely occupy asynchronous network executor threads.

The Runtime and applicable host infrastructure shall provide bounded blocking execution mechanisms.

### 114\. Commands

```text
src/commands/
├── mod.rs
├── command_request.rs
├── command_validation.rs
├── command_context.rs
├── command_dispatch.rs
├── command_preconditions.rs
├── command_receipt.rs
└── command_outcome.rs
```

### 115\. Queries

```text
src/queries/
├── mod.rs
├── query_request.rs
├── query_context.rs
├── query_validation.rs
├── query_dispatch.rs
├── query_filter_binding.rs
├── query_sort_binding.rs
├── query_projection_binding.rs
├── query_checkpoint_binding.rs
└── query_outcome.rs
```

The server shall distinguish commands that change state from queries that retrieve state.

It shall not expose arbitrary database queries as a substitute for authorised Application operations.

### PART XVII — IDEMPOTENCY AND FINANCIAL INTEGRITY

### 116\. Idempotency

```text
src/idempotency/
├── mod.rs
├── middleware.rs
├── request_key.rs
├── operation_identity_binding.rs
├── request_fingerprint.rs
├── scope_binding.rs
├── claim_binding.rs
├── replay_binding.rs
├── response_receipt.rs
│
├── resolution/
│   ├── mod.rs
│   ├── completed_operation.rs
│   ├── pending_operation.rs
│   ├── conflicting_request.rs
│   ├── uncertain_operation.rs
│   └── commitment_lookup.rs
│
└── recovery/
    ├── mod.rs
    ├── interrupted_claim.rs
    ├── lost_response.rs
    ├── claim_reconciliation.rs
    └── recovery_verification.rs
```

The existing `idempotency.rs` shall be expanded rather than discarded.

### 116.1 Existing behaviour to preserve

The inspected implementation documents:

* Persistent claim before execution.

* Same-key and same-fingerprint response replay.

* HTTP 422 for conflicting key reuse.

* HTTP 409 for an operation already in progress.

* Caller and Book-scoped claims.

* Optional idempotency headers.

### 116.2 Required improvements

Financial operations that require duplicate prevention shall not rely solely on clients voluntarily supplying an HTTP header.

The authoritative business operation must establish its own durable operation identity and uniqueness guarantees.

The HTTP fingerprint shall account for every semantically significant input, including applicable query parameters and operation revision.

Sensitive response replay must remain subject to current disclosure authorization.

### 117\. Financial commitment recovery

Client submits operation A

Ledger commitment succeeds

Connection fails before response arrives

Client retries operation A

Resolve original commitment

Return original authorised receiptNo duplicate financial posting

### 118\. Receipts

```text
src/receipts/
├── mod.rs
├── operation_receipt.rs
├── receipt_reference.rs
├── commitment_receipt_binding.rs
├── document_receipt_binding.rs
├── external_receipt_binding.rs
├── batch_receipt_binding.rs
├── receipt_disclosure.rs
└── receipt_verification.rs
```

A receipt shall identify the operation, authoritative scope, outcome, effective time, applicable commitment reference and recovery information.

The API server shall not fabricate commitment evidence.

### PART XVIII — PAGINATION AND STREAMING

### 119\. Pagination

```text
src/pagination/
├── mod.rs
├── pagination_request.rs
├── pagination_policy.rs
├── pagination_response.rs
│
├── cursors/
│   ├── mod.rs
│   ├── cursor_binding.rs
│   ├── cursor_encoding.rs
│   ├── cursor_validation.rs
│   ├── cursor_scope_binding.rs
│   ├── cursor_query_binding.rs
│   └── cursor_checkpoint_binding.rs
│
├── strategies/
│   ├── mod.rs
│   ├── keyset_binding.rs
│   ├── snapshot_binding.rs
│   └── legacy_offset_binding.rs
│
└── verification/
    ├── mod.rs
    ├── pagination_completeness.rs
    ├── cursor_isolation.rs
    └── pagination_consistency.rs
```

The existing pagination convention shall be preserved:

```json
{
  "items": [],
  "has_more": false,
  "next_cursor": null
}
```

Legacy array responses shall remain supported until explicitly migrated.

### 119.1 Scalability requirement

A page-size limit must not become a total collection limit.

A Book with billions of records shall remain traversable through authorised, indexed, bounded queries.

Cursors must be bound to their scope, query, ordering and applicable snapshot semantics.

### 120\. Streaming

```text
src/streaming/
├── mod.rs
├── stream_context.rs
├── stream_binding.rs
├── stream_lifecycle.rs
│
├── representations/
│   ├── mod.rs
│   ├── ndjson.rs
│   ├── binary.rs
│   ├── event_stream.rs
│   └── multipart.rs
│
├── controls/
│   ├── mod.rs
│   ├── backpressure.rs
│   ├── stream_budget.rs
│   ├── stream_deadline.rs
│   ├── cancellation.rs
│   └── disconnect.rs
│
└── recovery/
    ├── mod.rs
    ├── stream_checkpoint.rs
    ├── resume_binding.rs
    └── stream_completion.rs
```

The existing NDJSON capability shall evolve into genuine bounded end-to-end streaming where supported by the owning data source.

Merely converting an already-materialised large JSON array into separate lines is not sufficient.

### 121\. Uploads

```text
src/uploads/
├── mod.rs
├── upload_request.rs
├── upload_session_binding.rs
├── multipart_upload.rs
├── chunked_upload.rs
├── resumable_upload.rs
├── upload_budget.rs
├── content_validation_binding.rs
├── integrity_binding.rs
├── quarantine_binding.rs
├── upload_completion.rs
└── upload_recovery.rs
```

### 122\. Downloads

```text
src/downloads/
├── mod.rs
├── download_request.rs
├── content_reference.rs
├── download_authorization.rs
├── range_request.rs
├── content_stream.rs
├── integrity_metadata.rs
├── download_checkpoint.rs
├── cancellation.rs
└── download_verification.rs
```

Large documents, financial exports, Book backups and migration archives shall be streamed rather than loaded entirely into memory.

### PART XIX — REAL-TIME COMMUNICATION

### 123\. WebSockets

```text
src/sockets/
├── mod.rs
├── websocket_endpoint.rs
├── connection_context.rs
├── upgrade_validation.rs
├── connection_authentication.rs
├── connection_authorization.rs
│
├── channels/
│   ├── mod.rs
│   ├── channel_reference.rs
│   ├── channel_resolution.rs
│   ├── channel_authorization.rs
│   └── channel_scope_binding.rs
│
├── messages/
│   ├── mod.rs
│   ├── incoming_message.rs
│   ├── outgoing_message.rs
│   ├── message_validation.rs
│   ├── message_dispatch.rs
│   └── message_outcome.rs
│
├── flow_control/
│   ├── mod.rs
│   ├── bounded_queue.rs
│   ├── backpressure.rs
│   ├── slow_consumer.rs
│   └── connection_budget.rs
│
└── lifecycle/
    ├── mod.rs
    ├── heartbeat.rs
    ├── disconnect.rs
    ├── reconnect.rs
    ├── revocation.rs
    └── connection_draining.rs
```

The inspected socket handler accepts a channel path and creates an unbounded Tokio message queue.

The target implementation shall use bounded queues, verified channel membership and explicit connection lifecycle policies.

### 124\. Subscriptions

```text
src/subscriptions/
├── mod.rs
├── subscription_context.rs
├── subscription_request.rs
├── subscription_authorization.rs
├── subscription_binding.rs
├── event_filter_binding.rs
├── checkpoint_binding.rs
├── subscription_revocation.rs
└── subscription_recovery.rs
```

The Events crate remains authoritative for event semantics, ordering and delivery guarantees.

### PART XX — BATCHES AND BACKGROUND OPERATIONS

### 125\. Batch requests

```text
src/batches/
├── mod.rs
├── batch_request.rs
├── batch_validation.rs
├── batch_context.rs
├── batch_dispatch.rs
├── batch_operation_binding.rs
├── item_identity_binding.rs
├── item_outcome_binding.rs
├── batch_progress.rs
├── batch_receipt.rs
└── batch_recovery.rs
```

### 126\. Background jobs

```text
src/jobs/
├── mod.rs
├── job_submission.rs
├── job_reference.rs
├── job_status.rs
├── job_progress.rs
├── job_result.rs
├── job_cancellation.rs
├── job_receipt.rs
└── job_recovery.rs
```

The API server may submit and observe background jobs.

It shall not duplicate Worker scheduling or Runtime execution infrastructure.

### PART XXI — CONCURRENCY, RESOURCES AND RESILIENCE

### 127\. Consistency

```text
src/consistency/
├── mod.rs
├── consistency_context.rs
├── read_consistency_binding.rs
├── write_precondition_binding.rs
├── snapshot_binding.rs
├── checkpoint_binding.rs
├── read_after_write_binding.rs
└── consistency_outcome.rs
```

### 128\. Concurrency

```text
src/concurrency/
├── mod.rs
├── request_concurrency.rs
├── operation_concurrency_binding.rs
├── expected_revision.rs
├── conditional_request.rs
├── conflict_mapping.rs
├── authority_epoch_binding.rs
├── fencing_binding.rs
└── concurrency_verification.rs
```

Concurrency control over financial data remains authoritative in Application, Ledger Core and Database.

### 129\. Admission control

```text
src/admission/
├── mod.rs
├── admission_controller.rs
├── admission_policy.rs
├── request_permit.rs
├── queue_budget.rs
│
├── fairness/
│   ├── mod.rs
│   ├── tenant_fairness.rs
│   ├── book_fairness.rs
│   ├── actor_fairness.rs
│   └── workload_fairness.rs
│
└── overload/
    ├── mod.rs
    ├── overload_detection.rs
    ├── overload_response.rs
    ├── retry_guidance.rs
    └── load_shedding.rs
```

The existing `limits.rs` semaphore and deadline mechanisms shall be expanded here.

### 130\. Resources

```text
src/resources/
├── mod.rs
├── resource_context.rs
├── resource_budget_binding.rs
├── workload_classification.rs
├── request_body_budget.rs
├── response_budget.rs
├── connection_budget.rs
├── streaming_budget.rs
├── upload_budget.rs
├── calculation_budget.rs
├── memory_pressure_binding.rs
├── cpu_pressure_binding.rs
├── storage_pressure_binding.rs
└── resource_verification.rs
```

### 131\. Cancellation

```text
src/cancellation/
├── mod.rs
├── cancellation_context.rs
├── cancellation_binding.rs
├── client_disconnect.rs
├── deadline_expiration.rs
├── operation_cancellation.rs
├── committed_effect_protection.rs
└── cancellation_outcome.rs
```

Cancelling an HTTP request does not necessarily cancel an underlying database operation.

A committed transaction must remain committed even if its initiating client disconnects.

### 132\. Recovery

```text
src/recovery/
├── mod.rs
├── recovery_context.rs
├── interrupted_request.rs
├── uncertain_outcome.rs
├── operation_resolution.rs
├── commitment_resolution.rs
├── response_recovery.rs
├── dependency_recovery.rs
├── restart_reconciliation.rs
└── recovery_verification.rs
```

### 133\. Failure isolation

### Target multi-organisation isolation

Organisation A

Serving

Organisation B

Workload failure

Organisation C

Serving

Resource admission and failure containment

A tenant-specific failure should remain contained. Shared infrastructure failures require additional redundancy and recovery mechanisms.

One organisation's excessive workload must not consume all server resources indefinitely.

Absolute isolation from every shared infrastructure failure cannot be guaranteed by the API server alone.

### PART XXII — CACHE AND OUTBOUND TRANSPORT

### 134\. Caching

```text
src/caching/
├── mod.rs
├── cache_binding.rs
├── cache_context.rs
├── cache_key_binding.rs
├── cache_scope_binding.rs
├── cache_policy_binding.rs
├── cache_invalidation_binding.rs
├── conditional_response.rs
├── etag_binding.rs
└── cache_verification.rs
```

Cached financial reports must identify their applicable authoritative checkpoint.

A cached balance must never replace authoritative financial commitment state.

### 135\. Outbound transport

```text
src/outbound/
├── mod.rs
├── outbound_transport_binding.rs
├── outbound_request_context.rs
├── destination_validation.rs
├── transport_security_binding.rs
├── credential_binding.rs
├── deadline_binding.rs
├── response_budget.rs
├── outbound_outcome.rs
└── legacy_sender.rs
```

The existing `PlainHttp` implementation cannot reach HTTPS endpoints.

Its functionality shall migrate to a secure outbound transport owned by the appropriate Integrations or transport component.

The API server shall consume that transport rather than maintain another general-purpose HTTP client.

Required protections include destination authorization, TLS verification, controlled redirects, private-network access policy, bounded responses and prevention of server-side request forgery.

### PART XXIII — OFFLINE, SYNCHRONISATION AND FEDERATION

### 136\. Offline

```text
src/offline/
├── mod.rs
├── offline_context.rs
├── device_authority_binding.rs
├── offline_operation_binding.rs
├── deferred_operation_binding.rs
├── provisional_outcome_binding.rs
├── reconnect_binding.rs
└── offline_verification.rs
```

The API server shall support clients reconnecting after extended offline operation.

It shall not become a second offline execution engine.

### 137\. Synchronisation

```text
src/synchronization/
├── mod.rs
├── synchronization_context.rs
├── synchronization_binding.rs
├── device_scope_binding.rs
├── checkpoint_binding.rs
├── delta_stream_binding.rs
├── conflict_outcome_binding.rs
├── synchronization_receipt.rs
└── synchronization_verification.rs
```

### 138\. Synchronisation endpoints

```text
src/endpoints/synchronization/
├── mod.rs
├── routes.rs
├── capabilities.rs
├── device_registration.rs
├── synchronization_status.rs
├── checkpoints.rs
├── delta_submission.rs
├── delta_retrieval.rs
├── conflict_review.rs
└── reconciliation.rs
```

The Sync Server shall retain its specialised replication transport and coordination responsibilities.

The API server may expose authorised control and status operations without duplicating the replication engine.

### 139\. Distributed deployment

```text
src/distributed/
├── mod.rs
├── deployment_context.rs
├── instance_identity.rs
├── shared_state_binding.rs
├── authority_location_binding.rs
├── distributed_operation_binding.rs
├── failover_binding.rs
├── partition_outcome.rs
└── distributed_verification.rs
```

Clients

Load balancer / Gateway

API instance A

API instance B

API instance C

Authoritative Identity

Application services

Database infrastructure

Events and Worker

Target horizontal deployment with authoritative shared state and no dependence on a particular API instance for financial correctness.

The existing process-local session model requires explicit reconciliation before horizontal scaling can be certified.

### 140\. Federation

```text
src/federation/
├── mod.rs
├── federation_context.rs
├── deployment_identity_binding.rs
├── trust_binding.rs
├── federated_authority_binding.rs
├── federated_operation_binding.rs
├── document_exchange_binding.rs
├── federated_receipt.rs
├── external_checkpoint_binding.rs
└── federation_verification.rs
```

### 141\. Federation endpoints

```text
src/endpoints/federation/
├── mod.rs
├── routes.rs
├── capabilities.rs
├── trust_relationships.rs
├── exchange_requests.rs
├── document_exchange.rs
├── operation_receipts.rs
├── verification.rs
└── reconciliation.rs
```

Independent deployments shall retain their own identity, data, authority and financial sovereignty.

Federation shall not imply a globally shared database or unrestricted access to other deployments.

### PART XXIV — PRIVACY AND OBSERVABILITY

### 142\. Privacy

```text
src/privacy/
├── mod.rs
├── privacy_context.rs
├── disclosure_binding.rs
├── response_redaction.rs
├── field_projection.rs
├── sensitive_header_protection.rs
├── request_log_redaction.rs
├── response_log_redaction.rs
├── retention_binding.rs
└── privacy_verification.rs
```

Credentials, access tokens, private keys, sensitive payroll data and complete financial payloads shall not be indiscriminately recorded in server logs.

### 143\. Observability

```text
src/observability/
├── mod.rs
├── request_observation.rs
├── operation_observation.rs
├── correlation.rs
├── tracing_binding.rs
│
├── metrics/
│   ├── mod.rs
│   ├── request_metrics.rs
│   ├── latency_metrics.rs
│   ├── admission_metrics.rs
│   ├── error_metrics.rs
│   ├── stream_metrics.rs
│   └── dependency_metrics.rs
│
├── diagnostics/
│   ├── mod.rs
│   ├── structured_logging.rs
│   ├── diagnostic_context.rs
│   ├── diagnostic_redaction.rs
│   └── failure_reporting.rs
│
└── evidence/
    ├── mod.rs
    ├── audit_binding.rs
    ├── security_evidence_binding.rs
    └── operation_evidence_binding.rs
```

Operational telemetry shall remain distinct from authoritative audit evidence and financial records.

### 144\. Health

```text
src/health/
├── mod.rs
├── liveness.rs
├── readiness.rs
├── startup_health.rs
├── dependency_health.rs
├── capability_health.rs
├── degraded_state.rs
└── health_response.rs
```

| Health classification | Meaning                                  |
| --------------------- | ---------------------------------------- |
| Live                  | Process is functioning                   |
| Ready                 | Can safely accept applicable requests    |
| Degraded              | Some capabilities are unavailable        |
| Draining              | New work is restricted                   |
| Unavailable           | Required operation cannot safely execute |

A healthy process is not proof that every financial operation is available.

### PART XXV — ADMINISTRATION AND API DISCOVERY

### 145\. Administration

```text
src/administration/
├── mod.rs
├── administrative_context.rs
├── administrative_authority.rs
├── operational_status.rs
├── configuration_binding.rs
├── maintenance_binding.rs
├── capability_management.rs
└── administrative_verification.rs
```

### 146\. Administrative endpoints

```text
src/endpoints/administration/
├── mod.rs
├── routes.rs
├── server_status.rs
├── dependency_status.rs
├── capability_status.rs
├── configuration_status.rs
├── maintenance_requests.rs
├── backup_requests.rs
├── restoration_requests.rs
├── integrity_verification.rs
└── operational_diagnostics.rs
```

Administrative endpoints must not provide unrestricted shell execution or arbitrary database mutation.

### 147\. Monetization endpoints

```text
src/endpoints/monetization/
├── mod.rs
├── routes.rs
├── book_entitlements.rs
├── available_capabilities.rs
├── applicable_subscriptions.rs
├── subscription_status.rs
├── trial_status.rs
└── billing_evidence.rs
```

Subscription information shall remain scoped to the applicable Book context.

### 148\. Discovery

```text
src/discovery/
├── mod.rs
├── capability_catalogue.rs
├── service_catalogue_binding.rs
├── route_catalogue.rs
├── operation_catalogue.rs
├── document_catalogue_binding.rs
├── calculator_catalogue_binding.rs
├── automation_catalogue_binding.rs
├── schema_discovery.rs
├── openapi_binding.rs
└── discovery_verification.rs
```

The published service catalogue, actual routes and available authoritative operations must agree.

No endpoint shall be advertised as operational when its implementation is a placeholder.

### 149\. Versioning

```text
src/versioning/
├── mod.rs
├── api_version.rs
├── contract_revision.rs
├── capability_revision.rs
├── version_negotiation.rs
├── compatibility_policy.rs
├── deprecation_metadata.rs
└── version_verification.rs
```

The existing server shall be strengthened in place.

Versioned public contracts may evolve where necessary, but this must not create a separate V2 ledger, server architecture or duplicated business implementation.

### PART XXVI — COMPATIBILITY AND EXISTING FILE MIGRATION

### 150\. Compatibility

```text
src/compatibility/
├── mod.rs
├── legacy_router.rs
├── legacy_routes.rs
├── legacy_headers.rs
├── legacy_payloads.rs
├── legacy_responses.rs
├── legacy_calculators.rs
├── legacy_pagination.rs
├── legacy_identity.rs
├── legacy_websocket.rs
├── legacy_service_prefixes.rs
├── legacy_graphql.rs
└── compatibility_verification.rs
```

Legacy compatibility must not preserve insecure behaviour merely because a client previously depended on it.

Security-sensitive migrations shall have explicit transition contracts.

### 151\. Existing file migration map

| Existing file           | Target destination                                                   |
| ----------------------- | -------------------------------------------------------------------- |
| main.rs                 | Minimal executable and Bootstrap                                     |
| lib.rs                  | Public facade, Composition and Routing                               |
| records.rs              | Domain endpoint modules and shared request/response bindings         |
| identity.rs             | Identity endpoints and authoritative Identity/Application operations |
| accounting_book.rs      | Accounting endpoint hierarchy                                        |
| accounting_standards.rs | Accounting Standards endpoints                                       |
| idempotency.rs          | Idempotency subsystem                                                |
| limits.rs               | Admission, Resources and Cancellation                                |
| outbound.rs             | Secure transport binding                                             |
| pagination.rs           | Pagination and Streaming                                             |
| service_bank_feed.rs    | Banking/Bank Feed endpoints                                          |
| sockets.rs              | WebSockets and Subscriptions                                         |
| tenancy_gate.rs         | Tenancy and Authorization enforcement                                |

### 152\. Decomposing `records.rs`

The existing 616 KB file requires systematic decomposition.

The migration shall proceed by operation family:

* Inventory existing handlers and published routes.

* Identify authoritative domain owners.

* Identify reusable orchestration currently implemented inside handlers.

* Move reusable business orchestration into Application.

* Introduce typed request and response bindings.

* Move handlers into their appropriate endpoint modules.

* Preserve published addresses.

* Preserve applicable response contracts.

* Add explicit security metadata.

* Verify route parity and financial behaviour before removing the old implementation.

This shall not be a cosmetic file-splitting exercise.

### PART XXVII — CONFIGURATION AND DEPLOYMENT

### 153\. Configuration files

```text
configuration/
├── README.md
├── server.schema.json
├── network.schema.json
├── transport-security.schema.json
├── admission.schema.json
├── resources.schema.json
├── streaming.schema.json
├── deployment.schema.json
│
└── examples/
    ├── development.toml
    ├── production.toml
    ├── self-hosted.toml
    ├── resource-constrained.toml
    ├── distributed.toml
    └── federated.toml
```

These are deployment configurations, not industry-specific Book profiles.

### 154\. Deployment hierarchy

```text
deployment/
├── README.md
│
├── containers/
│   ├── Containerfile
│   ├── healthcheck.md
│   └── runtime-configuration.md
│
├── standalone/
│   ├── installation.md
│   ├── configuration.md
│   └── service-management.md
│
├── self-hosted/
│   ├── installation.md
│   ├── network-security.md
│   ├── backup-and-recovery.md
│   └── upgrade.md
│
├── distributed/
│   ├── load-balancing.md
│   ├── instance-management.md
│   ├── shared-state.md
│   └── rolling-upgrade.md
│
└── federation/
    ├── deployment-identity.md
    ├── trust-configuration.md
    └── exchange-configuration.md
```

Existing repository-level deployment infrastructure shall remain authoritative. These files should reference it rather than establish competing deployment definitions.

### 155\. Deployment scalability

| Environment                     | Target execution model                                      |
| ------------------------------- | ----------------------------------------------------------- |
| Development                     | Explicitly isolated development configuration               |
| Resource-constrained server     | Small validated resource budgets                            |
| Single self-hosted installation | Standalone server with authoritative storage                |
| Organisation server             | Concurrent Book workloads                                   |
| Large institutional deployment  | Multiple API instances                                      |
| Government deployment           | Independently governed infrastructure                       |
| International deployment        | Distributed regional infrastructure                         |
| Federated deployment            | Independent installations exchanging authorised information |

No fixed number of users, organisations or Books shall be embedded in the server's business architecture.

### PART XXVIII — MANDATORY INVARIANTS

### 156\. API server invariants

| ID      | Requirement                                  |
| ------- | -------------------------------------------- |
| API-001 | Safe Rust only                               |
| API-002 | Preserve existing package identity           |
| API-003 | No duplicate Ledger Core                     |
| API-004 | No duplicate Accounting engine               |
| API-005 | No duplicate calculation engine              |
| API-006 | No duplicate Automation engine               |
| API-007 | No duplicate Runtime scheduler               |
| API-008 | No duplicate Database engine                 |
| API-009 | No duplicate security evaluator              |
| API-010 | Authoritative Application invocation         |
| API-011 | Explicit route identity                      |
| API-012 | Route security metadata required             |
| API-013 | Published catalogue matches available routes |
| API-014 | No ambiguous route registration              |
| API-015 | Verified ingress provenance                  |
| API-016 | No trust in arbitrary identity headers       |
| API-017 | Verified authentication                      |
| API-018 | Verified Book scope                          |
| API-019 | Verified organisation scope                  |
| API-020 | Resource-level authorization                 |
| API-021 | Field-level disclosure enforcement           |
| API-022 | RBAC integration                             |
| API-023 | ABAC integration                             |
| API-024 | Security obligation enforcement              |
| API-025 | Delegation enforcement                       |
| API-026 | Revocation enforcement                       |
| API-027 | Entitlement enforcement                      |
| API-028 | No production default signing secret         |
| API-029 | Validated production configuration           |
| API-030 | Protected direct deployment                  |
| API-031 | Exact monetary serialization                 |
| API-032 | No floating-point monetary substitution      |
| API-033 | Typed input validation                       |
| API-034 | Missing and malformed inputs distinguished   |
| API-035 | Stable operation identity                    |
| API-036 | Durable idempotency binding                  |
| API-037 | Conflicting replay rejected                  |
| API-038 | No unauthorised response replay              |
| API-039 | No duplicate intended financial effects      |
| API-040 | No fabricated financial commitment           |
| API-041 | Uncertain outcomes explicitly represented    |
| API-042 | No blind financial retry                     |
| API-043 | Authoritative commitment recovery            |
| API-044 | Cancellation preserves committed effects     |
| API-045 | Continuous reporting supported               |
| API-046 | Authoritative report checkpoints             |
| API-047 | Provisional results distinguished            |
| API-048 | Bounded pagination                           |
| API-049 | No total collection ceiling                  |
| API-050 | Scope-bound cursors                          |
| API-051 | Bounded streaming                            |
| API-052 | Streaming backpressure                       |
| API-053 | Bounded upload processing                    |
| API-054 | Bounded download processing                  |
| API-055 | Authorised WebSocket channels                |
| API-056 | Bounded WebSocket queues                     |
| API-057 | Long-lived connection revocation             |
| API-058 | Authoritative document definitions           |
| API-059 | No automatic posting from unverified OCR     |
| API-060 | No unauthorised document signatures          |
| API-061 | Document disclosure enforcement              |
| API-062 | No independent actuarial mathematics         |
| API-063 | No hardcoded industry profiles               |
| API-064 | No hardcoded subscription prices             |
| API-065 | No independent money-transfer service        |
| API-066 | Configurable resource budgets                |
| API-067 | Tenant-aware workload admission              |
| API-068 | Blocking work isolation                      |
| API-069 | Graceful shutdown                            |
| API-070 | Failure containment                          |
| API-071 | Dependency availability reporting            |
| API-072 | No unrestricted outbound transport           |
| API-073 | Secure outbound communication                |
| API-074 | Privacy-preserving diagnostics               |
| API-075 | No credential leakage                        |
| API-076 | Authoritative cache consistency              |
| API-077 | Offline operation compatibility              |
| API-078 | Synchronisation contract compatibility       |
| API-079 | Distributed authority enforcement            |
| API-080 | Federated sovereignty                        |
| API-081 | Self-hosting support                         |
| API-082 | Stable published route contracts             |
| API-083 | Explicit compatibility migrations            |
| API-084 | No circular crate dependencies               |
| API-085 | No production placeholders                   |
| API-086 | Requirement-to-test traceability             |
| API-087 | Independently verifiable outcomes            |
| API-088 | No arbitrary database mutation endpoint      |
| API-089 | No unrestricted administrative execution     |
| API-090 | No duplicated authoritative business state   |

### PART XXIX — DESIGN DOCUMENTATION

### 157\. Master documents

```text
api-server/
├── AGENTS.md
├── README.md
├── API-SERVER-DESIGN.md
├── API-SERVER-CONTRACT.md
└── CHANGELOG.md
```

### 158\. Machine-readable contracts

```text
contracts/
├── README.md
├── route-descriptor.schema.json
├── route-security.schema.json
├── request-context.schema.json
├── response-envelope.schema.json
├── operation-receipt.schema.json
├── error-response.schema.json
├── pagination.schema.json
├── cursor.schema.json
├── streaming.schema.json
├── capability.schema.json
├── requirements-registry.json
├── ownership-registry.json
│
├── routes/
├── requests/
├── responses/
├── errors/
├── security/
├── operations/
├── documents/
├── streaming/
├── compatibility/
└── conformance/
```

Published contracts shall be reconciled with the repository's root contract hierarchy and existing wire definitions.

### 159\. Normative specifications

```text
specifications/
├── API-SEMANTIC-CONTRACT.md
├── SERVER-LIFECYCLE.md
├── CONFIGURATION-CONTRACT.md
├── DEPENDENCY-COMPOSITION.md
├── TRANSPORT-CONTRACT.md
├── ROUTE-REGISTRATION.md
├── ROUTE-SECURITY.md
├── REQUEST-CONTRACT.md
├── RESPONSE-CONTRACT.md
├── ERROR-CONTRACT.md
├── AUTHENTICATION-BINDING.md
├── AUTHORIZATION-BINDING.md
├── TENANCY-ENFORCEMENT.md
├── SECURITY-ENFORCEMENT.md
├── ENTITLEMENT-ENFORCEMENT.md
├── APPLICATION-INVOCATION.md
├── FINANCIAL-OPERATION-CONTRACT.md
├── MONETARY-WIRE-CONTRACT.md
├── COMMITMENT-RECEIPTS.md
├── IDEMPOTENCY-CONTRACT.md
├── PAGINATION-CONTRACT.md
├── STREAMING-CONTRACT.md
├── WEBSOCKET-CONTRACT.md
├── SUBSCRIPTION-CONTRACT.md
├── UPLOAD-CONTRACT.md
├── DOWNLOAD-CONTRACT.md
├── DOCUMENT-API-CONTRACT.md
├── CALCULATION-API-CONTRACT.md
├── ACTUARIAL-API-CONTRACT.md
├── BATCH-REQUEST-CONTRACT.md
├── BACKGROUND-JOB-BINDING.md
├── CONSISTENCY-CONTRACT.md
├── CONCURRENCY-CONTRACT.md
├── ADMISSION-CONTROL.md
├── RESOURCE-PROTECTION.md
├── CANCELLATION-CONTRACT.md
├── RECOVERY-CONTRACT.md
├── CACHE-BINDING.md
├── OUTBOUND-TRANSPORT.md
├── OFFLINE-COMPATIBILITY.md
├── SYNCHRONIZATION-BINDING.md
├── DISTRIBUTED-DEPLOYMENT.md
├── FEDERATION-CONTRACT.md
├── PRIVACY-CONTRACT.md
├── OBSERVABILITY-CONTRACT.md
├── HEALTH-CONTRACT.md
├── API-DISCOVERY.md
├── API-VERSIONING.md
└── COMPATIBILITY-CONTRACT.md
```

### 160\. Supporting design documents

```text
docs/
├── RESPONSIBILITY_BOUNDARIES.md
├── DEPENDENCY_CONTRACT.md
├── DATA_MODEL.md
├── INVARIANTS.md
├── REPOSITORY_BASELINE.md
├── SERVER_ARCHITECTURE.md
├── BOOTSTRAP.md
├── CONFIGURATION.md
├── COMPOSITION.md
├── LIFECYCLE.md
├── NETWORK_TRANSPORT.md
├── ROUTING.md
├── MIDDLEWARE.md
├── REQUEST_PROCESSING.md
├── RESPONSE_PROCESSING.md
├── EXECUTION_CONTEXT.md
├── AUTHENTICATION.md
├── AUTHORIZATION.md
├── TENANCY.md
├── SECURITY_INTEGRATION.md
├── ENTITLEMENTS.md
├── ENDPOINT_CATALOGUE.md
├── APPLICATION_DISPATCH.md
├── FINANCIAL_INTEGRITY.md
├── CONTINUOUS_REPORTING.md
├── IDEMPOTENCY.md
├── PAGINATION.md
├── STREAMING.md
├── WEBSOCKETS.md
├── SUBSCRIPTIONS.md
├── UPLOADS.md
├── DOWNLOADS.md
├── DOCUMENT_API.md
├── DOCUMENT_CATALOGUE.md
├── MULTIMODAL_API.md
├── INTELLIGENCE_API.md
├── ACTUARIAL_API.md
├── AUTOMATION_API.md
├── BATCH_PROCESSING.md
├── BACKGROUND_OPERATIONS.md
├── COMMITMENT_RECEIPTS.md
├── CONSISTENCY.md
├── CONCURRENCY.md
├── ADMISSION_CONTROL.md
├── RESOURCE_MANAGEMENT.md
├── CANCELLATION.md
├── RECOVERY.md
├── CACHING.md
├── OUTBOUND_TRANSPORT.md
├── OFFLINE_COMPATIBILITY.md
├── SYNCHRONIZATION.md
├── DISTRIBUTED_EXECUTION.md
├── FEDERATION.md
├── PRIVACY.md
├── OBSERVABILITY.md
├── HEALTH.md
├── ADMINISTRATION.md
├── API_DISCOVERY.md
├── VERSIONING.md
├── COMPATIBILITY.md
├── MIGRATION.md
├── SCALABILITY.md
├── PERFORMANCE.md
├── DEPLOYMENT.md
├── VERIFICATION.md
├── IMPLEMENTATION_PLAN.md
└── READINESS.md
```

### 161\. Common integration documents

```text
docs/integration/common/
├── COMMON_INTEGRATION.md
├── MONEY_INTEGRATION.md
├── CURRENCY_INTEGRATION.md
├── UNITS_INTEGRATION.md
├── CALENDAR_INTEGRATION.md
├── JURISDICTION_INTEGRATION.md
├── STANDARDS_INTEGRATION.md
├── CLASSIFICATION_INTEGRATION.md
├── FINANCIAL_INSTRUMENTS_INTEGRATION.md
├── COMMODITIES_INTEGRATION.md
├── MARKET_DATA_INTEGRATION.md
├── VALUATION_INTEGRATION.md
├── FINANCIAL_MATH_INTEGRATION.md
├── ACTUARIAL_INTEGRATION.md
├── STATISTICS_INTEGRATION.md
├── ECONOMIC_EVENTS_INTEGRATION.md
└── CONTRACTS_INTEGRATION.md
```

### 162\. Application and kernel integration

```text
docs/integration/application/
├── APPLICATION_INTEGRATION.md
├── APPLICATION_USE_CASES.md
├── OPERATION_DISPATCH_BINDING.md
├── TRANSACTION_COORDINATION_BINDING.md
├── CALCULATION_SURFACE_BINDING.md
├── AUTOMATION_HANDS_INTEGRATION.md
└── OPERATION_RECOVERY_BINDING.md

docs/integration/kernel/
├── LEDGER_CORE_INTEGRATION.md
├── LEDGER_SERVICES_INTEGRATION.md
├── FINANCIAL_COMMITMENT_BINDING.md
└── LEDGER_VERIFICATION_BINDING.md
```

### 163\. Domain integration documents

```text
docs/integration/domains/
├── ACCOUNTING_INTEGRATION.md
├── ASSETS_INTEGRATION.md
├── LIABILITIES_INTEGRATION.md
├── EQUITY_INTEGRATION.md
├── OWNERSHIP_INTEGRATION.md
├── FINANCE_INTEGRATION.md
├── BANKING_INTEGRATION.md
├── PAYMENTS_INTEGRATION.md
├── RECEIVABLES_INTEGRATION.md
├── PAYABLES_INTEGRATION.md
├── INVOICING_INTEGRATION.md
├── TREASURY_INTEGRATION.md
├── INVESTMENT_INTEGRATION.md
├── TAXATION_INTEGRATION.md
├── PAYROLL_INTEGRATION.md
├── PENSIONS_INTEGRATION.md
├── INSURANCE_INTEGRATION.md
├── ACTUARIAL_INTEGRATION.md
├── RISK_INTEGRATION.md
├── BUDGETING_INTEGRATION.md
├── COSTING_INTEGRATION.md
├── REPORTING_INTEGRATION.md
├── ANALYTICS_INTEGRATION.md
├── CONSOLIDATION_INTEGRATION.md
├── CATALOGUE_INTEGRATION.md
├── PROCUREMENT_INTEGRATION.md
├── SALES_INTEGRATION.md
├── INVENTORY_INTEGRATION.md
├── MANUFACTURING_INTEGRATION.md
├── TRANSPORT_INTEGRATION.md
├── LOGISTICS_INTEGRATION.md
├── CONTRACTS_INTEGRATION.md
├── PROJECTS_INTEGRATION.md
├── ENVIRONMENTAL_INTEGRATION.md
├── NPO_INTEGRATION.md
├── PARTNERSHIPS_INTEGRATION.md
├── GOVERNANCE_INTEGRATION.md
├── COMPLIANCE_INTEGRATION.md
├── AUDIT_INTEGRATION.md
├── DATA_INTEGRATION.md
├── DOMAIN_IDENTITY_INTEGRATION.md
├── SECURITY_INTEGRATION.md
├── AUTOMATION_INTEGRATION.md
├── WORKFLOW_INTEGRATION.md
├── INTELLIGENCE_INTEGRATION.md
└── MULTIMODAL_INTEGRATION.md
```

### 164\. Platform integration documents

```text
docs/integration/platform/
├── PLATFORM_IDENTITY_INTEGRATION.md
├── TENANCY_INTEGRATION.md
├── BOOKS_INTEGRATION.md
├── DOCUMENTS_INTEGRATION.md
├── RBAC_INTEGRATION.md
├── ABAC_INTEGRATION.md
├── EVENTS_INTEGRATION.md
├── NOTIFICATIONS_INTEGRATION.md
├── ALERTS_INTEGRATION.md
├── WEBHOOKS_INTEGRATION.md
├── CACHE_INTEGRATION.md
├── OFFLINE_SYNC_INTEGRATION.md
├── MONETIZATION_INTEGRATION.md
├── ADMIN_INTEGRATION.md
└── INTEGRATIONS_CONTRACT.md
```

### 165\. Infrastructure integration documents

```text
docs/integration/infrastructure/
├── DATABASE_INTEGRATION.md
├── SQLITE_CONFORMANCE.md
├── POSTGRESQL_CONFORMANCE.md
├── RUNTIME_INTEGRATION.md
├── WORKER_INTEGRATION.md
├── LOCAL_RUNTIME_INTEGRATION.md
├── SYNC_SERVER_INTEGRATION.md
├── GATEWAY_INTEGRATION.md
├── WIRE_INTEGRATION.md
├── NETWORK_TRANSPORT_INTEGRATION.md
├── DISTRIBUTED_DEPLOYMENT_INTEGRATION.md
└── SELF_HOSTING_INTEGRATION.md
```

These documents describe direct or transitive integration requirements. They do not imply that every component must become a direct API server dependency.

### 166\. Document-family specifications

```text
docs/documents/
├── UNIVERSAL_DOCUMENT_API.md
├── DOCUMENT_DISCOVERY.md
├── DOCUMENT_AUTHORITY.md
├── DOCUMENT_LIFECYCLE.md
├── DOCUMENT_FINANCIAL_EFFECTS.md
├── DOCUMENT_UPLOADS.md
├── DOCUMENT_DOWNLOADS.md
├── DOCUMENT_STREAMING.md
├── DOCUMENT_IDEMPOTENCY.md
├── DOCUMENT_RECOVERY.md
│
├── commercial/
│   ├── SALES_DOCUMENTS.md
│   ├── PROCUREMENT_DOCUMENTS.md
│   ├── INVOICING_DOCUMENTS.md
│   └── CONTRACT_DOCUMENTS.md
│
├── financial/
│   ├── ACCOUNTING_DOCUMENTS.md
│   ├── FINANCIAL_STATEMENTS.md
│   ├── BANKING_DOCUMENTS.md
│   ├── TREASURY_DOCUMENTS.md
│   ├── TAX_DOCUMENTS.md
│   ├── ASSET_DOCUMENTS.md
│   ├── PAYROLL_DOCUMENTS.md
│   ├── BUDGET_DOCUMENTS.md
│   ├── INSURANCE_DOCUMENTS.md
│   └── ACTUARIAL_DOCUMENTS.md
│
├── operational/
│   ├── INVENTORY_DOCUMENTS.md
│   ├── WAREHOUSE_DOCUMENTS.md
│   ├── STOCK_TRANSFER_DOCUMENTS.md
│   ├── STOCK_COUNT_DOCUMENTS.md
│   ├── STOCK_QUALITY_DOCUMENTS.md
│   ├── STOCK_CUSTODY_DOCUMENTS.md
│   ├── STOCK_VALUATION_DOCUMENTS.md
│   ├── STOCK_LOSS_DOCUMENTS.md
│   ├── STOCK_PLANNING_DOCUMENTS.md
│   ├── MANUFACTURING_DOCUMENTS.md
│   ├── TRANSPORT_DOCUMENTS.md
│   ├── FREIGHT_DOCUMENTS.md
│   ├── LOGISTICS_DOCUMENTS.md
│   ├── INTERNATIONAL_TRADE_DOCUMENTS.md
│   ├── PROJECT_DOCUMENTS.md
│   └── ENVIRONMENTAL_DOCUMENTS.md
│
└── organisational/
    ├── HUMAN_RESOURCES_DOCUMENTS.md
    ├── GOVERNANCE_DOCUMENTS.md
    ├── LEGAL_DOCUMENTS.md
    ├── AUDIT_DOCUMENTS.md
    ├── RISK_DOCUMENTS.md
    ├── COMPLIANCE_DOCUMENTS.md
    ├── GOVERNMENT_DOCUMENTS.md
    ├── NONPROFIT_DOCUMENTS.md
    ├── COMMUNITY_DOCUMENTS.md
    ├── PERSONAL_DOCUMENTS.md
    ├── HOUSEHOLD_DOCUMENTS.md
    └── ADMINISTRATIVE_DOCUMENTS.md
```

### 167\. Architecture documentation

```text
docs/architecture/
├── overview.md
├── dependency-model.md
├── ownership-model.md
├── deployment-model.md
├── lifecycle-model.md
├── transport-model.md
├── routing-model.md
├── middleware-model.md
├── request-model.md
├── response-model.md
├── security-model.md
├── tenancy-model.md
├── application-invocation-model.md
├── financial-operation-model.md
├── idempotency-model.md
├── pagination-model.md
├── streaming-model.md
├── document-api-model.md
├── websocket-model.md
├── concurrency-model.md
├── resource-model.md
├── recovery-model.md
├── offline-model.md
├── distributed-model.md
├── federation-model.md
└── verification-model.md
```

### 168\. Per-subsystem documentation

```text
docs/subsystems/
├── bootstrap/
├── configuration/
├── composition/
├── lifecycle/
├── state/
├── transport/
├── routing/
├── middleware/
├── request/
├── response/
├── context/
├── authentication/
├── authorization/
├── tenancy/
├── security/
├── entitlements/
├── endpoints/
├── dispatch/
├── execution/
├── idempotency/
├── pagination/
├── streaming/
├── sockets/
├── subscriptions/
├── uploads/
├── downloads/
├── documents/
├── queries/
├── commands/
├── batches/
├── jobs/
├── receipts/
├── consistency/
├── concurrency/
├── admission/
├── resources/
├── cancellation/
├── recovery/
├── caching/
├── outbound/
├── integrations/
├── offline/
├── synchronization/
├── distributed/
├── federation/
├── privacy/
├── observability/
├── health/
├── administration/
├── discovery/
├── versioning/
├── compatibility/
└── verification/
```

### 169\. Per-file design documentation

```text
docs/components/
├── Cargo.toml.md
├── main.md
├── lib.md
├── error.md
├── result.md
│
├── routing/
│   ├── route_registry.md
│   ├── route_descriptor.md
│   └── route_validation.md
│
├── endpoints/
│   ├── accounting/
│   │   └── journals/
│   │       ├── prepare.md
│   │       ├── validate.md
│   │       ├── submit.md
│   │       └── commitment_status.md
│   │
│   └── documents/
│       └── content/
│           ├── upload.md
│           └── download.md
│
└── ...mirror every approved source file
```

Every substantive component shall document:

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
AUTHENTICATION_REQUIREMENTS
AUTHORIZATION_REQUIREMENTS
TENANCY_REQUIREMENTS
SECURITY_REQUIREMENTS
PRIVACY_REQUIREMENTS
VALIDATION
PERSISTENCE_REQUIREMENTS
TRANSACTION_BOUNDARIES
ATOMICITY
CONSISTENCY
ISOLATION
DURABILITY
DETERMINISM
IDEMPOTENCY
CONCURRENCY
CANCELLATION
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

Shared normative requirements shall be referenced rather than copied repeatedly.

### PART XXX — TESTING AND VERIFICATION

### 170\. Existing integration tests

The repository already contains substantial HTTP integration coverage.

Verified filenames include:

| Existing test                 | Area                    |
| ----------------------------- | ----------------------- |
| accounting_end_to_end_http.rs | Accounting              |
| ledger_http.rs                | Ledger                  |
| general_ledger_http.rs        | Ledger reporting        |
| identity_http.rs              | Identity                |
| mfa_auth_http.rs              | Authentication          |
| mfa_http.rs                   | MFA                     |
| organisations_http.rs         | Organisations           |
| idempotency_http.rs           | Duplicate prevention    |
| pagination_http.rs            | Pagination              |
| paging_past_the_cap.rs        | Collection traversal    |
| book_sync_http.rs             | Synchronisation         |
| encrypted_backup_http.rs      | Backup                  |
| automation_engine_http.rs     | Automation              |
| event_bus_http.rs             | Events                  |
| documents_http.rs             | Documents               |
| multimodal_http.rs            | Multimodal              |
| bank_feed_prefix_http.rs      | Route compatibility     |
| graphql_http.rs               | GraphQL surface         |
| npo_scale_http.rs             | Nonprofit scale         |
| first_run_http.rs             | Initial operation       |
| parity.rs                     | Existing service parity |

All existing tests and parity fixtures shall be preserved until their requirements are explicitly superseded.

Their presence does not establish that they currently pass.

### 171\. Expanded test hierarchy

```text
tests/
├── support/
├── unit/
├── contracts/
├── bootstrap/
├── configuration/
├── lifecycle/
├── routing/
├── middleware/
├── transport/
├── requests/
├── responses/
├── authentication/
├── authorization/
├── tenancy/
├── security/
├── entitlements/
├── endpoints/
├── accounting/
├── ledger/
├── financial_integrity/
├── financial_domains/
├── operational_domains/
├── actuarial/
├── documents/
├── multimodal/
├── intelligence/
├── automation/
├── workflow/
├── idempotency/
├── pagination/
├── streaming/
├── sockets/
├── subscriptions/
├── uploads/
├── downloads/
├── batches/
├── jobs/
├── receipts/
├── consistency/
├── concurrency/
├── admission/
├── resources/
├── cancellation/
├── recovery/
├── caching/
├── outbound/
├── integrations/
├── offline/
├── synchronization/
├── distributed/
├── federation/
├── privacy/
├── observability/
├── compatibility/
├── parity/
├── property_based/
├── fuzzing/
├── fault_injection/
├── security_adversarial/
├── end_to_end/
└── scale/
```

### 172\. Critical security tests

```text
tests/security_adversarial/
├── forged_identity_header.rs
├── untrusted_gateway.rs
├── missing_authentication.rs
├── invalid_token.rs
├── revoked_session.rs
├── expired_session.rs
├── missing_book_scope.rs
├── cross_book_access.rs
├── cross_organisation_access.rs
├── path_scope_conflict.rs
├── privilege_escalation.rs
├── object_authorization.rs
├── field_disclosure.rs
├── unauthorized_document_download.rs
├── unauthorized_websocket_channel.rs
├── websocket_revocation.rs
├── idempotency_replay_disclosure.rs
├── cursor_scope_escape.rs
├── malformed_request.rs
├── oversized_request.rs
├── decompression_resource_exhaustion.rs
├── outbound_destination_validation.rs
├── outbound_redirect_validation.rs
├── production_secret_validation.rs
└── route_security_coverage.rs
```

### 173\. Financial integrity tests

```text
tests/financial_integrity/
├── exact_monetary_wire.rs
├── journal_commitment.rs
├── unbalanced_journal_rejection.rs
├── duplicate_financial_operation.rs
├── conflicting_operation_identity.rs
├── concurrent_posting.rs
├── concurrent_period_closing.rs
├── closed_period_rejection.rs
├── authoritative_reversal.rs
├── lost_commitment_response.rs
├── commitment_status_recovery.rs
├── cancellation_after_commitment.rs
├── continuous_reporting.rs
├── report_checkpoint_consistency.rs
├── document_to_ledger.rs
├── invoice_to_receivable.rs
├── inventory_to_accounting.rs
└── payroll_to_ledger.rs
```

These tests shall exercise authoritative Ledger and Accounting implementations through the API.

They shall not implement competing financial validation algorithms.

### 174\. Fault injection

```text
tests/fault_injection/
├── startup_dependency_failure.rs
├── database_unavailable.rs
├── database_commit_response_lost.rs
├── runtime_unavailable.rs
├── worker_unavailable.rs
├── request_deadline_expired.rs
├── client_disconnect.rs
├── interrupted_upload.rs
├── interrupted_download.rs
├── interrupted_stream.rs
├── slow_websocket_consumer.rs
├── event_delivery_failure.rs
├── outbound_provider_timeout.rs
├── cache_unavailable.rs
├── security_service_unavailable.rs
├── authority_revoked_mid_operation.rs
├── network_partition.rs
├── instance_restart.rs
├── distributed_failover.rs
├── shutdown_during_commitment.rs
└── recovery_interruption.rs
```

### 175\. Critical acceptance scenarios

| Scenario                               | Required result                                  |
| -------------------------------------- | ------------------------------------------------ |
| Production secret absent               | Startup refused                                  |
| Client forges identity header          | No unauthorised access                           |
| Gateway unavailable                    | Direct server remains protected                  |
| Book membership revoked                | Protected access refused                         |
| Cross-organisation query               | No unauthorised disclosure                       |
| Invalid monetary representation        | Explicit validation failure                      |
| Duplicate financial request            | Original intended effect established once        |
| Commit succeeds but response is lost   | Original outcome recoverable                     |
| Same key with different operation      | Conflict rejected                                |
| Request times out during posting       | Outcome uncertainty preserved                    |
| Report requested before period closing | Authorised report available                      |
| Large collection requested             | Bounded traversal                                |
| Cursor reused in another Book          | Refused                                          |
| Slow streaming client                  | Backpressure enforced                            |
| Large document upload                  | Bounded streaming                                |
| WebSocket channel unauthorized         | Upgrade or subscription refused                  |
| WebSocket authority revoked            | Access terminated or revalidated                 |
| OCR result contains wrong amount       | No unauthorised financial commitment             |
| External provider unavailable          | Explicit unavailable or uncertain outcome        |
| One tenant exhausts its budget         | Other workloads protected where resources permit |
| Server instance crashes                | Durable operations remain recoverable            |
| New document type registered           | No fundamental server redesign                   |
| New Book type registered               | No fundamental server redesign                   |
| New domain capability added            | Registry-driven endpoint extension               |

### 176\. Benchmarks

```text
benches/
├── request_decoding.rs
├── response_encoding.rs
├── route_resolution.rs
├── middleware_overhead.rs
├── authentication_binding.rs
├── authorization_binding.rs
├── tenancy_binding.rs
├── application_dispatch.rs
├── idempotency_binding.rs
├── pagination.rs
├── ndjson_streaming.rs
├── binary_streaming.rs
├── concurrent_requests.rs
├── websocket_connections.rs
├── upload_processing.rs
├── download_processing.rs
├── tenant_fairness.rs
├── graceful_shutdown.rs
└── resource_consumption.rs
```

No throughput or latency figure shall be presented as achieved without reproducible measurement.

### 177\. Scale testing

### Illustrative API capacity planning

Adjust assumptions to estimate workload. These are not measured Vimbai performance results.

Active clients

Requests per client/sec

Average latency (ms)

API instances

Total requests/sec

### 5,000

Average in-flight requests

### 1,000

Requests/sec per instance

### 1,250

In-flight per instance

### 250

Assumes evenly distributed, steady-state traffic. Actual capacity depends on workload, storage, network, CPU, memory and security costs.

### 178\. Fixtures

```text
fixtures/
├── route_descriptors/
├── request_payloads/
├── response_payloads/
├── authentication_evidence/
├── authority_contexts/
├── book_scopes/
├── organisation_scopes/
├── financial_operations/
├── monetary_values/
├── commitment_receipts/
├── pagination_cursors/
├── stream_checkpoints/
├── document_types/
├── document_uploads/
├── actuarial_requests/
├── automation_requests/
├── websocket_messages/
├── interrupted_operations/
├── external_outcomes/
├── offline_operations/
├── federated_operations/
└── conformance_vectors/
```

### PART XXXI — OPERATIONS AND ENGINEERING EVIDENCE

### 179\. Operational documents

```text
docs/operations/
├── installation.md
├── startup.md
├── configuration.md
├── production-security.md
├── certificate-management.md
├── gateway-integration.md
├── identity-configuration.md
├── route-registration.md
├── capacity-planning.md
├── workload-admission.md
├── monitoring.md
├── health-checks.md
├── graceful-shutdown.md
├── rolling-upgrades.md
├── financial-operation-recovery.md
├── uncertain-outcome-resolution.md
├── streaming-operations.md
├── document-operations.md
├── backup-and-restoration.md
├── offline-reconnection.md
├── distributed-deployment.md
├── federation.md
├── incident-response.md
└── troubleshooting.md
```

### 180\. Engineering evidence

```text
docs/evidence/
├── repository-baseline.md
├── architectural-decisions.md
├── dependency-inventory.md
├── consumer-inventory.md
├── existing-route-inventory.md
├── target-route-inventory.md
├── endpoint-ownership.md
├── contract-reconciliation.md
├── security-coverage.md
├── compatibility-evidence.md
│
├── financial-integrity/
├── authentication/
├── authorization/
├── tenancy/
├── security/
├── concurrency/
├── idempotency/
├── recovery/
├── streaming/
├── integration/
├── migration/
├── benchmarks/
└── readiness/
```

### 181\. Verification tools

```text
tools/
├── README.md
├── route_inventory/
├── route_collision_check/
├── contract_coverage/
├── security_metadata_check/
├── compatibility_check/
├── dependency_check/
└── readiness_evidence/
```

Where equivalent repository-level `xtask` functionality exists, these checks shall be integrated there instead of creating competing tooling.

### PART XXXII — IMPLEMENTATION ROADMAP

### 182\. Ordered implementation phases

| Phase | Required work                                         |
| ----- | ----------------------------------------------------- |
| 1     | Complete repository governance discovery              |
| 2     | Audit every existing API server source file           |
| 3     | Inventory every published route                       |
| 4     | Reconcile Gateway and service catalogue               |
| 5     | Audit all existing API consumers                      |
| 6     | Approve responsibility boundaries                     |
| 7     | Preserve existing tests and parity fixtures           |
| 8     | Establish master design and normative contract        |
| 9     | Establish validated production configuration          |
| 10    | Remove insecure production secret fallback            |
| 11    | Establish trusted ingress provenance                  |
| 12    | Establish authoritative authentication context        |
| 13    | Establish exact route security classifications        |
| 14    | Strengthen tenancy enforcement                        |
| 15    | Integrate RBAC and ABAC                               |
| 16    | Integrate authoritative Security obligations          |
| 17    | Establish typed request extraction                    |
| 18    | Establish structured response mapping                 |
| 19    | Establish authoritative route registry                |
| 20    | Establish shared Application invocation               |
| 21    | Decompose records.rs                                  |
| 22    | Decompose identity.rs                                 |
| 23    | Decompose accounting_book.rs                          |
| 24    | Reconcile calculation registry                        |
| 25    | Strengthen financial idempotency                      |
| 26    | Establish commitment recovery                         |
| 27    | Establish continuous reporting contracts              |
| 28    | Strengthen pagination                                 |
| 29    | Establish end-to-end bounded streaming                |
| 30    | Strengthen WebSocket authorization                    |
| 31    | Replace unbounded connection queues                   |
| 32    | Establish secure outbound transport binding           |
| 33    | Establish bounded blocking execution                  |
| 34    | Establish tenant-aware admission                      |
| 35    | Establish graceful shutdown                           |
| 36    | Establish universal document API                      |
| 37    | Expand Multimodal and Intelligence bindings           |
| 38    | Expand Automation and Workflow bindings               |
| 39    | Establish remaining financial endpoint families       |
| 40    | Establish remaining operational endpoint families     |
| 41    | Establish actuarial endpoint contracts                |
| 42    | Establish offline and synchronisation contracts       |
| 43    | Establish distributed session and authority semantics |
| 44    | Establish federation contracts                        |
| 45    | Establish observability and health contracts          |
| 46    | Complete per-file design documentation                |
| 47    | Complete security-adversarial testing                 |
| 48    | Complete financial-integrity testing                  |
| 49    | Complete fault-injection testing                      |
| 50    | Complete scale and resource verification              |
| 51    | Complete compatibility verification                   |
| 52    | Complete D4 design assessment                         |
| 53    | Implement remaining approved specifications           |
| 54    | Complete production-readiness verification            |

The highest priority is securing and strengthening the existing server before introducing additional endpoint families.

### PART XXXIII — READINESS ASSESSMENT

### 183\. D4 design readiness

### API server — D4 review tracker

0/25

### 0%

Complete repository governance discovery

Complete all source-file inspection

Complete route inventory

Reconcile Gateway and published service catalogue

Audit existing consumers

Approve responsibility boundaries

Approve dependency architecture

Approve production configuration contract

Approve authentication contract

Approve tenancy enforcement

Approve RBAC and ABAC integration

Approve Security enforcement contract

Approve typed request and response contracts

Approve financial operation contract

Approve idempotency and recovery semantics

Approve pagination and streaming contracts

Approve WebSocket security contract

Approve document API contract

Approve Application integration

Approve resource and concurrency contracts

Approve offline and distributed semantics

Approve federation semantics

Complete per-file specifications

Complete requirement-to-test traceability

Independent design review

Manual design-review tracker, not an independently measured repository readiness percentage.

### 184\. Production-readiness requirements

Production approval shall require verified evidence of compilation, passing tests, financial correctness, security enforcement, concurrent operation correctness, crash recovery, deployment compatibility, bounded resource consumption and independently reproducible performance.

D4 design readiness does not itself mean the server is production ready.

### 185\. Repository inspection and limitations

| Verification item                      | Status                             |
| -------------------------------------- | ---------------------------------- |
| Actual repository accessed             | Verified                           |
| Commit pinned                          | Verified                           |
| Source directory inventory             | Verified                           |
| Cargo manifest                         | Read completely                    |
| main.rs                                | Read completely                    |
| outbound.rs                            | Read completely                    |
| Remaining ten source files             | Initial portions inspected         |
| Existing test filenames                | Partially inventoried              |
| Existing security findings             | Grounded in inspected source       |
| Expanded master design                 | Provided                           |
| Previously discussed document families | Incorporated                       |
| Complete 144-entry paginated inventory | Outstanding                        |
| Complete records.rs inspection         | Outstanding                        |
| Complete route and consumer audit      | Outstanding                        |
| Full AGENTS.md and ADR reconciliation  | Outstanding                        |
| Open PR and branch reconciliation      | Outstanding                        |
| Unpublished Security contracts         | Not independently verified         |
| Individual supporting documents        | Specified, not separately authored |
| Compilation and test execution         | Not performed                      |
| Repository modifications               | None                               |
| D4 certification                       | Outstanding                        |

The expanded endpoint families, file structures and supporting contracts are proposed architecture. They are not claims that those implementations already exist.

I inspected the actual repository before developing this design, but the API server contains substantial source code that has not yet been read in full. Consequently, this document is a comprehensive target design, not a completed file-by-file repository audit or frozen D4 specification.

### PART XXXIV — ULTIMATE VIMBAI API SERVER

### 186\. Target architecture

Individuals

Households

Communities

Businesses

Governments

Global institutions

Authorised network access

### VIMBAI API SERVER

Universal secure application host

Zero-trust

Concurrent

Deterministic

Idempotent

Recoverable

Resource-aware

Extensible

Observable

Self-hostable

Offline-compatible

Distributed

Federated

Privacy-first

Verifiable

Resilient

Shared Application operations

Accounting

Ledger Core

Ledger Services

Financial domains

Operational domains

Calculations

Documents

Automation Hands

Security

Platform services

Runtime

Database

### 187\. Final architectural principle

| Component        | Fundamental responsibility                                   |
| ---------------- | ------------------------------------------------------------ |
| Gateway          | Directs external traffic                                     |
| API Server       | Receives, protects and exposes authorised network operations |
| Wire             | Establishes canonical representations                        |
| Identity         | Establishes who is acting                                    |
| Tenancy          | Establishes applicable scope                                 |
| Security         | Establishes what is permitted                                |
| Application      | Coordinates complete business operations                     |
| Intelligence     | Determines what may be useful                                |
| Automation       | Determines what an approved rule requires                    |
| Automation Hands | Invokes approved automation operations                       |
| Workflow         | Establishes process transitions                              |
| Domains          | Establish business meaning                                   |
| Calculations     | Establish mathematical results                               |
| Accounting       | Establishes financial treatment                              |
| Ledger Core      | Establishes authoritative financial commitment               |
| Ledger Services  | Exposes ledger-derived information                           |
| Runtime          | Provides execution resources                                 |
| Worker           | Executes background workloads                                |
| Database         | Provides durable persistence                                 |
| Documents        | Establishes documentary information                          |
| Events           | Communicates authoritative outcomes                          |
| Sync Server      | Supports authoritative replication                           |

The API server shall be Vimbai's secure network-facing door, not Vimbai itself.

Whether a transaction originates from an Android phone, a desktop application, a self-hosted server, an automated rule, a transport operator, a multinational company or a government institution, it must ultimately reach the same authoritative business operations and financial integrity mechanisms.

That architecture allows Vimbai to expand across financial and operational capabilities without rewriting the API server whenever a new Book, document, service or domain is introduced.

Most importantly, it preserves a single authoritative implementation of Accounting, Ledger Core, Security and every other business responsibility.


## TRUST design upgrade: implementation handoff

Preserve existing owners, compatibility obligations and published interfaces. Treat the evidence packet as additional design and test requirements; do not enable behavior from documentation alone.

See [repository adoption and verification](../../../review/BATCH-118-REPOSITORY-ADOPTION.md). The existing design above is retained verbatim. These additions are proposed requirements, not runtime evidence or blanket supersession.

**Batch 095 reconciliation.** Address shape agreement and generated OpenAPI explain declared coverage, not live authorization or actual HTTP effects. See [xtask companion coverage](../../../review/BATCH-095-XTASK-COVERAGE.md).

**Batch 087 implementation handoff reconciliation.** Hold new writers and restore only proven compatible routes while preserving durable effects. See [operation contracts](../../../review/BATCH-087-OPERATION-INDEX.md) and [acceptance method](../../../review/BATCH-087-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 086 implementation handoff reconciliation.** Mount explicit opted-in draft-only route and keep all documented legacy journal aliases separate. See [operation contracts](../../../review/BATCH-086-OPERATION-INDEX.md) and [acceptance method](../../../review/BATCH-086-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 085 implementation handoff reconciliation.** No new mounted route is claimed for this local wave; leave older endpoint responses unchanged. See [operation contracts](../../../review/BATCH-085-OPERATION-INDEX.md) and [acceptance method](../../../review/BATCH-085-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 055 implementation handoff reconciliation.** Keep provider lifecycle, bank matching and Accounting effects separate in API responses. Compare canonical operation digests and maintain authoritative resolution of uncertain replies. See [operation contracts](../../../review/BATCH-055-OPERATION-INDEX.md) and [acceptance method](../../../review/BATCH-055-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 054 implementation handoff reconciliation.** Model trusted external observations as separate typed actions, not provider instructions. Keep reply loss, duplicate identity, pending state and existing owner results distinct. See [operation contracts](../../../review/BATCH-054-OPERATION-INDEX.md) and [acceptance method](../../../review/BATCH-054-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 053 implementation handoff reconciliation.** Use stable scoped identities, exact Money and typed substage responses. Transport status alone cannot prove original AP allocation or posting. See [operation contracts](../../../review/BATCH-053-OPERATION-INDEX.md) and [acceptance method](../../../review/BATCH-053-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 052 implementation handoff reconciliation.** Separate stage identity and accepted stock outcomes from draft, cancellation attempts and carrier milestones. Stable digest and expected revision for every protected write. See [operation contracts](../../../review/BATCH-052-OPERATION-INDEX.md) and [acceptance method](../../../review/BATCH-052-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 051 implementation handoff reconciliation.** Proposed dispatch and destination receipt require different owner actions and exact stage scopes. A generic status response cannot prove cross-state atomicity or receipt. See [operation contracts](../../../review/BATCH-051-OPERATION-INDEX.md) and [acceptance method](../../../review/BATCH-051-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 050 implementation handoff reconciliation.** Separate scopes for observation, independent recount, review and adjustment. Redact expected/prior counts to blind actors regardless of transport projection. See [operation contracts](../../../review/BATCH-050-OPERATION-INDEX.md) and [acceptance method](../../../review/BATCH-050-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 049 implementation handoff reconciliation.** Explicitly type duplicate conflicts, revised source intent, exact allocation and current approval; capture or OCR confidence does not create accepted supplier bill evidence. See [operation contracts](../../../review/BATCH-049-OPERATION-INDEX.md) and [acceptance method](../../../review/BATCH-049-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 048 implementation handoff reconciliation.** Original duplicate status is not a durable equivalence proof. Expose separate exact owner and stage outcomes in the proposed profile. See [operation contracts](../../../review/BATCH-048-OPERATION-INDEX.md) and [acceptance method](../../../review/BATCH-048-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 047 implementation handoff reconciliation.** Require distinct scopes and proofs for export, staged import, retained state readback, enrollment and activation. Never qualify these solely by transport status. See [operation contracts](../../../review/BATCH-047-OPERATION-INDEX.md) and [acceptance method](../../../review/BATCH-047-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 046 implementation handoff reconciliation.** Expose pending result, matched, approved review, posted and artifact custody as separate stages where applicable. Retain legacy response compatibility explicitly. See [operation contracts](../../../review/BATCH-046-OPERATION-INDEX.md) and [acceptance method](../../../review/BATCH-046-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 045 implementation handoff reconciliation.** Close, reconcile, approve, publish, inspect, initiate delivery and resolve original outcome are separately typed scopes and stages. Preserve characterized legacy responses without representing accepted request as proof of financial or report effects. See [operation contracts](../../../review/BATCH-045-OPERATION-INDEX.md) and [acceptance method](../../../review/BATCH-045-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 044 implementation handoff reconciliation.** Wire acceptance, sync forwarding, original owner disposition, payment observation and financial recognition are independent. Preserve mounted legacy routes and scope before any proposed API change. No compatibility promise for invented endpoints. See [operation contracts](../../../review/BATCH-044-OPERATION-INDEX.md) and [acceptance method](../../../review/BATCH-044-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 043 compatibility and cutover reconciliation.** Alias/method inventory establishes an observable surface, not equivalence or protected admission. Prove old and target response shape, qualified exact amount, refusal and ownership separately per observed route. A successful legacy response must not cause recognition or posting to be inferred. [Implementation gates](../../../review/BATCH-043-IMPLEMENTATION-GATES.md) · [Synthetic verification contracts](../../../review/BATCH-043-ACCEPTANCE-INDEX.md). The existing text remains intact. No runtime check was run.

**Batch 109 reconciliation.** Maintain cursor/array and prefix compatibility while qualifying current scope, cancellation, effect receipts, and partial reporting explicitly. See [depth review](../../../review/BATCH-109-GATEWAY-ENGINE-PACKET.md).

**Batch 110 reconciliation.** Verification cannot authorize publishing or routing. Resolve lost response by original scope and exact destination. See [depth review](../../../review/BATCH-110-BACKUP-RECOVERY-PACKET.md).


# Ownership

This file owns backend startup, readiness and API boundaries.

# Does not own

This file does not own Book permission, journal approval or settlement.

# Invariants

Revision 51 source observation at 2187ba166dcc (blob 071fc9bcbd97fbcf00ed480efd89a836d223d33d): Server has separate idempotency, limits, records and protected owner paths.

Proposed readiness behavior: Protected dispatch only after scope/capability/admission checks; receipt proof is never inferred from generic 2xx.

Revision 50 source observation at 2187ba166dcc (blob 071fc9bcbd97fbcf00ed480efd89a836d223d33d): API server has its own deployment role and route architecture.
Proposed readiness behavior: Readiness identifies required store, writer authority and exact artifact; liveness remains independent of temporary backend degradation.

Observed pinned source `rust/apps/api-server/src/lib.rs:947` (`pub fn router() -> Router {`): The application host exposes an explicit router composition entry point, separate from the calculation and business owners.

Reconciliation rule: Require each documented read-only route to identify its owner result and response revision; the API route being present does not qualify the result or imply the backend executed.

# Integration

```text
qualified release inputs and intended environment
   ↓
backend startup, readiness and API boundaries
   ↓
operations and release evidence consumers
```

# Scalability

No semantic limit is imposed on eligible deployment profiles, versions or evidence. Enforce scoped resource budgets.

# Determinism

Freeze exact inputs, digest, configuration cut and readiness probe generation.

# Resource safety

Use bounded work; do not expose privileged telemetry or mutate active state from an unqualified check.

# Errors

Distinguish refused, failed, NotRun, unqualified and unknown outcome.

# Serialization

Record deployment role, actual artifact/config generations, target profile, cutoff and typed evidence independently. Redact secrets and protected identifiers.

Record deployment role, actual artifact/config generations, target profile, cutoff and typed evidence independently. Redact secrets and protected identifiers.

# Testing

File-specific proposed acceptance (NotRun): Given a registered calculation route with an unavailable mock calculator, return a distinct unavailable outcome without manufacturing a successful result envelope.

Proposed acceptance IDs GW02, GW04, GW06, GW09 in PROFILE-ACCEPTANCE.md. These cases are NotRun.

Proposed acceptance IDs DR01, DR04, DR05 in PROFILE-ACCEPTANCE.md. These cases are NotRun.


---

[Original pinned companion retained verbatim above.]


---

## Revision 51: protected API route and proof contract

**Route negotiation.** Release registry entries carry stable operation ID, normalized method/path, mount rewrite policy, representation/API version, supported deployment modes, authenticated actor requirement, authority owners, required feature and resources. Derive and compare route against actual router and gateway, including exact mount transformation; do not conflate registered, reachable, configured and qualified. For unsupported protected semantics, return an explicit unsupported result before owner invocation, never redirect to weaker compatibility. Preserve old aliases and shapes on compatibility surfaces.

**Admission and scope.** Strip untrusted caller assertions. In protected mode bind verified principal, session and authentication epoch, tenant/Book, current grant, required obligations, content schema, request digest, original operation key and resource budget before dispatch. Tenancy determines the authoritative Book membership path. Verify rights again at owner effect and outward disclosure. Unknown profile metadata or cached membership neither grants nor transfers rights. Scope stream, pagination cursor and cached results to exact source cut, normalized filters and current authorisation. After revocation, do not release bytes from old scope, including metadata.

**Results.** A 2xx or socket acknowledgement can indicate staged bytes, submitted operation, computed value or actual owner effect; keep typed representations distinct. A refusal before dispatch is not Unknown; timeout or disconnect after possible dispatch is Unknown until original scoped identity resolves. Replay same digest only where owner handles it idempotently, and require authoritative receipt before presenting Posted. For outbound requests, secure transport availability is an independent requirement; no implicit scheme downgrade. Stream checkpoints acknowledge only durable contiguous verified frames; require terminal manifest as applicable and bounded resource admission. The CLI/API catalogue records source-history assumptions so shallow-clone failure cannot become a passing parity claim. GW01–GW12 remain proposed fixtures.

## Rev175: Api Server file-level implementation readiness

The pinned map contains 1,761 Rust paths. This overlay adds 1,723 scoped colocated contracts and preserves original source and design content. [Acceptance and compatibility](API-SERVER-ACCEPTANCE-175.md) documents the qualified boundary; new acceptance is NotRun. Twenty-five adversarial fixtures are outside this scope. Existing implementations stay unchanged.

Worked for 1m 20s

### VIMBAI GATEWAY — COMPREHENSIVE SYSTEM DESIGN

Target directory: `rust/crates/adapters/gateway/` Existing Cargo package: `vimbai_gateway` Architectural layer: Infrastructure adapters Implementation language: Safe Rust Target design readiness: D4 Design strategy: Expand and strengthen the existing implementation without duplicating other crates. Repository: [Benwellonedge28/Vimbai](https://github.com/Benwellonedge28/Vimbai?utm_source=chatgpt.com)

### PART I — Repository inspection

### 1\. Verified repository baseline

I accessed the Vimbai repository through the Repository Manager and inspected the Gateway crate at the following commit:

```text
cfb7ff9c0a3993b8323ebc9ff5daadac3769939c
```

The Gateway crate already exists. Its current purpose is particularly important: it provides equivalent gateway enforcement for Vimbai processes that operate without the external Go gateway, including local installations and synchronisation servers.

The expanded architecture must preserve this principle.

### 2\. Existing directory structure

The repository currently contains:

```text
rust/crates/adapters/gateway/
├── Cargo.toml
└── src/
    ├── addresses.rs
    ├── gateway.rs
    └── lib.rs
```

| Existing file    | Size         |
| ---------------- | ------------ |
| Cargo.toml       | 476 bytes    |
| src/addresses.rs | 7,905 bytes  |
| src/gateway.rs   | 5,483 bytes  |
| src/lib.rs       | 886 bytes    |
| Total            | 14,750 bytes |

There is no separate Gateway design document or dedicated tests directory in the inspected crate tree.

### 3\. Existing dependencies

The actual Cargo manifest declares:

| Dependency   | Purpose                                            |
| ------------ | -------------------------------------------------- |
| axum 0.7     | HTTP middleware and WebSocket support              |
| chrono 0.4   | Time used in token verification                    |
| serde_json 1 | Structured request and response data               |
| vimbai_sso   | Authoritative platform authentication              |
| tower 0.5    | Service composition and internal request execution |

The crate inherits its version, edition, licence and authors from the workspace.

It already declares:

```rust
#![forbid(unsafe_code)]
```

These foundations shall be preserved.

### 4\. Existing Gateway responsibilities

The inspected `gateway.rs` implements:

* Bearer-token extraction.

* Token verification through `vimbai_sso`.

* Replacement of client-supplied `X-User-Id` on authenticated requests.

* Book membership checks through the engine.

* Deployment-profile restrictions.

* Published-address rewriting.

* Query-string preservation during rewriting.

* Structured authentication and access refusals.

The existing `Gateway` structure contains:

```rust
pub struct Gateway {
    pub secret: String,
    pub mounts: Vec<Mount>,
    pub unserved: Vec<Mount>,
    pub engine: Router,
}
```

The crate explicitly states that it must not independently reproduce the engine's routing table, Book membership database or authentication authority.

That is a sound architectural boundary which shall remain fundamental to the expanded design.

### 5\. Existing address-management architecture

I also inspected the complete `addresses.rs` implementation.

The existing Gateway uses the same service manifest as the external Go gateway:

```text
gateway/go/config/services.json
```

The manifest is compiled into the Rust binary through `include_str!`.

This is an important existing mechanism for preventing independently maintained routing tables.

### Existing public interfaces

| Interface        | Responsibility                                              |
| ---------------- | ----------------------------------------------------------- |
| Mount            | Published service prefix and prefix-stripping configuration |
| Mount::route()   | Translate published address to engine address               |
| mounts()         | Load service mounts from the manifest                       |
| mounts_for()     | Determine mounts enabled by a deployment profile            |
| mounts_without() | Determine mounts excluded from a deployment profile         |
| mount_for()      | Match a request to a service prefix                         |
| engine_path()    | Resolve the engine address                                  |
| manifest()       | Access the compiled service manifest                        |
| Gateway          | Gateway middleware configuration                            |
| check()          | Request authentication, membership and routing enforcement  |

### Existing address translation

```text
Published address:
    /book-sync/books

Engine address:
    /books
```

Services that do not require prefix stripping are forwarded unchanged.

The current implementation correctly distinguishes whole path segments when matching service mounts. For example, `/audit` does not automatically match `/audition`.

### 6\. Existing tests

Although there is no dedicated tests directory, `addresses.rs` contains five inline tests covering:

* Stripped service prefixes.

* Unstripped service prefixes.

* Whole-segment prefix matching.

* Compiled manifest coverage.

* Deployment-profile service restrictions.

These tests shall be preserved and expanded.

### 7\. Identified weaknesses

The complete Gateway source inspection identifies several areas requiring improvement.

| Existing behaviour                                                      | Required improvement                                                                     |
| ----------------------------------------------------------------------- | ---------------------------------------------------------------------------------------- |
| Public routes use starts_with() against five prefixes                   | Use explicit method-aware and segment-aware public route declarations                    |
| Public-route handling returns before identity-header sanitisation       | Remove untrusted internal headers before any public or protected routing decision        |
| Entire /identity prefix bypasses gateway authentication                 | Distinguish public authentication endpoints from protected identity-management endpoints |
| Book membership is checked only when X-Book-Id exists                   | Require authoritative Book scope for every Book-scoped operation                         |
| Membership requests interpolate the Book ID into a URI                  | Validate identifiers and safely construct internal requests                              |
| Membership verification treats any successful HTTP status as sufficient | Consume explicit authoritative membership or access evidence                             |
| Membership failures become a Boolean false                              | Distinguish denied access, unavailable authority and invalid evidence                    |
| Token verification directly receives a shared secret string             | Bind to authoritative Identity credential-verification interfaces                        |
| Gateway.secret is publicly accessible                                   | Encapsulate credentials and prevent accidental disclosure                                |
| Invalid manifest JSON returns an empty mount list                       | Fail configuration validation rather than silently weaken routing                        |
| Malformed service entries are silently omitted                          | Validate the complete manifest                                                           |
| Unmatched paths are forwarded unchanged                                 | Explicitly distinguish approved engine-native routes from unknown routes                 |
| URI rewrite failures leave the original URI in place                    | Reject invalid or ambiguous routing outcomes                                             |
| Mount::route() slices paths using prefix length                         | Ensure the prefix is validated before slicing                                            |
| Gateway reads the wall clock directly                                   | Use authoritative, testable time context where supported                                 |
| No dedicated middleware integration tests were found                    | Add comprehensive authentication, scope and routing verification                         |

These are source-level findings. Whether each weakness is exploitable in a deployed Vimbai instance depends on the engine, external gateway and runtime enforcement layers, which require separate reconciliation.

### PART II — Institutional purpose

### 8\. What Vimbai Gateway shall become

Vimbai Gateway shall become the common request-admission, transport-enforcement and service-addressing infrastructure for Vimbai.

It shall allow Vimbai to operate consistently across:

Offline mobile

Desktop

Self-hosted

Cloud

Enterprise

Federated

Government

Embedded

Distributed

A Vimbai installation shall not become insecure merely because it operates without an external gateway, without cloud services or without an internet connection.

The Rust Gateway shall enforce the applicable request-boundary contracts regardless of deployment topology.

### 9\. Fundamental architectural distinction

Gateway is not the application, security authority or financial engine.

Its responsibility is to establish that a request:

* Arrived through a supported interface.

* Is structurally valid.

* Targets a published and available operation.

* Carries valid authentication evidence where required.

* Has an unambiguous authorised scope.

* Satisfies applicable admission requirements.

* Can be forwarded to its authoritative application handler.

* Receives an accurate, appropriately protected response.

The authoritative application and domain components determine whether the requested business operation can actually be performed.

### PART III — External Gateway reconciliation

### 10\. Existing Go Gateway

The repository also contains a separate external Gateway under:

```text
gateway/go/
├── DESIGN.md
├── README.md
├── main.go
├── main_test.go
├── events.go
├── go.mod
├── go.sum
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

The Rust Gateway must not become an independently evolving implementation of the same security and routing rules.

Both Gateways must conform to one authoritative Gateway contract.

### 11\. Verified differences between the Gateways

| Responsibility             | Rust Gateway                            | Go Gateway                                             |
| -------------------------- | --------------------------------------- | ------------------------------------------------------ |
| Authentication             | vimbai_sso verification                 | Go JWT verification utility                            |
| Public routes              | Fixed prefix list                       | Manifest-based authentication configuration            |
| Caller-header sanitisation | Removes X-User-Id after authentication  | Removes several identity headers before authentication |
| Book access                | Internal engine membership request      | Book-sync HTTP membership request                      |
| Membership caching         | No cache in inspected implementation    | Fixed 60-second cache                                  |
| Book role propagation      | Not established by inspected middleware | Injects Book role and tier                             |
| Address manifest           | Shared compiled manifest                | Shared service manifest                                |
| Circuit breaker            | Not present                             | Middleware file exists                                 |
| Rate limiting              | Not present                             | Middleware file exists                                 |
| Retry                      | Not present                             | Middleware file exists                                 |

The existence of the Go middleware files does not establish that their complete behaviour has been verified.

The fixed membership cache requires particular attention because revoked membership could remain represented by stale cached evidence.

### 12\. Target Gateway architecture

Vimbai clients and authorised external systems

External Gateway

Cluster and network ingress

Rust Gateway

Embedded and runtime request boundary

### Shared Gateway contract

Routing

Authentication

Scope

Admission

Errors

Capabilities

Security

Resources

Compatibility

Application orchestration

Ledger Core

Accounting

Inventory

Transport

Documents

Books

Security

Database

Other components

Whether the Go Gateway is eventually retired in favour of a Rust deployment Gateway requires a separate architectural decision. This design does not silently authorise that replacement.

### PART IV — Responsibility boundaries

### 13\. Authoritative component ownership

| Component         | Authoritative responsibility                                           |
| ----------------- | ---------------------------------------------------------------------- |
| Gateway           | Request admission, addressing, transport enforcement and forwarding    |
| Wire              | Canonical serialization and published message contracts                |
| Database          | Durable persistence and storage transactions                           |
| Application       | Business-operation orchestration                                       |
| Runtime           | Execution, scheduling and distributed workload coordination            |
| Platform Identity | Authentication and identity evidence                                   |
| Domain Identity   | Economic and legal identity                                            |
| Security          | Security policies, decisions, obligations and enforcement requirements |
| RBAC              | Role-based authorisation                                               |
| ABAC              | Attribute-based authorisation                                          |
| Tenancy           | Organisation and Book access authority                                 |
| Books             | Book definitions, lifecycle and portable containers                    |
| Documents         | Document meaning, representation and lifecycle                         |
| Ledger Core       | Financial commitment invariants                                        |
| Ledger Services   | Ledger-derived services                                                |
| Accounting        | Accounting recognition, measurement and treatment                      |
| Offline Sync      | Application-level replication and reconciliation                       |
| Events            | Event publication and subscription semantics                           |
| Webhooks          | External webhook delivery                                              |
| Integrations      | External provider and system connectivity                              |
| Cache             | General-purpose caching                                                |
| Admin             | Administrative control plane                                           |
| Monetization      | Commercial entitlements                                                |
| Multimodal        | OCR+, scanning and multimodal extraction                               |
| Inventory         | Physical stock and movement rules                                      |
| Catalogue         | Product and service definitions                                        |
| Transport         | Transportation operations                                              |
| Audit             | Independent audit assessment                                           |
| Compliance        | Regulatory compliance                                                  |

### 14\. Gateway non-responsibilities

Gateway shall not implement independent versions of:

```text
Financial calculations
Double-entry validation
Ledger posting
Accounting principles
Inventory valuation
Tax calculations
Actuarial calculations
Currency conversion
Database persistence
Book membership databases
Password verification
Token issuance
Cryptographic algorithms
RBAC or ABAC evaluation
Security policy engines
Approval engines
Document generation
OCR or multimodal extraction
Book encryption formats
Synchronisation protocols
General event brokers
Webhook delivery engines
External provider connectors
General caching engines
Commercial subscription calculations
Money transfer networks
```

Gateway may enforce requirements supplied by these components but shall not redefine their authoritative rules.

### PART V — Complete root architecture

### 15\. Proposed expanded crate

```text
rust/crates/adapters/gateway/
├── AGENTS.md
├── Cargo.toml
├── README.md
├── CHANGELOG.md
├── GATEWAY-DESIGN.md
├── GATEWAY-CONTRACT.md
│
├── src/
├── contracts/
├── specifications/
├── configuration/
├── docs/
├── fixtures/
├── tests/
├── benches/
├── examples/
└── tools/
```

The existing Cargo package `vimbai_gateway` shall be preserved.

### 16\. Existing source preservation

| Existing file | Expansion strategy                                                  |
| ------------- | ------------------------------------------------------------------- |
| lib.rs        | Stable public facade                                                |
| addresses.rs  | Compatibility facade over canonical addressing and manifest modules |
| gateway.rs    | Compatibility facade over request-admission middleware              |
| Cargo.toml    | Controlled dependency expansion                                     |

Existing interfaces shall remain compatible during migration wherever their behaviour is correct and secure.

### PART VI — Gateway foundations

### 17\. Foundation modules

```text
src/foundation/
├── mod.rs
├── gateway_identity.rs
├── gateway_instance.rs
├── deployment_identity.rs
├── request_identity.rs
├── correlation_identity.rs
├── operation_reference.rs
├── service_reference.rs
├── endpoint_reference.rs
├── protocol_reference.rs
├── contract_revision.rs
├── temporal_context.rs
└── invariants.rs
```

These modules establish Gateway-specific foundations.

Shared identifiers, time representations and other universal primitives shall be reused from Common where available.

### 18\. Canonical contracts

```text
src/contracts/
├── mod.rs
├── gateway_contract.rs
├── request_contract.rs
├── response_contract.rs
├── admission_contract.rs
├── routing_contract.rs
├── authentication_binding.rs
├── authority_binding.rs
├── dispatch_contract.rs
├── transport_contract.rs
├── capability_contract.rs
├── resource_contract.rs
└── conformance_contract.rs
```

Contracts shall establish semantic requirements independently of Axum, Tower or the external Go Gateway wherever practical.

### PART VII — Gateway lifecycle

### 19\. Gateway instance management

```text
src/lifecycle/
├── mod.rs
├── gateway_state.rs
├── startup.rs
├── configuration_loading.rs
├── startup_validation.rs
├── readiness.rs
├── activation.rs
├── configuration_reload.rs
├── draining.rs
├── graceful_shutdown.rs
├── interrupted_shutdown.rs
└── lifecycle_verification.rs
```

A Gateway instance shall not become ready until its applicable route manifest, security bindings, deployment profile and required application handlers have been validated.

Invalid configuration shall result in restricted operation or startup failure, not unrestricted access.

### PART VIII — Configuration

### 20\. Gateway configuration

```text
src/configuration/
├── mod.rs
├── gateway_configuration.rs
├── configuration_schema.rs
├── configuration_revision.rs
├── configuration_validation.rs
│
├── sources/
│   ├── mod.rs
│   ├── compiled_manifest.rs
│   ├── configuration_file.rs
│   ├── environment.rs
│   ├── deployment_binding.rs
│   └── secret_reference.rs
│
├── policies/
│   ├── mod.rs
│   ├── admission_policy_binding.rs
│   ├── routing_policy.rs
│   ├── transport_policy_binding.rs
│   ├── resource_policy.rs
│   └── reliability_policy.rs
│
└── reload/
    ├── mod.rs
    ├── configuration_candidate.rs
    ├── compatibility_validation.rs
    ├── atomic_activation.rs
    └── configuration_rollback.rs
```

Configuration shall be validated as a complete candidate before activation.

A partially loaded manifest shall not silently become the active routing configuration.

### PART IX — Service manifest

### 21\. Canonical manifest infrastructure

```text
src/manifest/
├── mod.rs
├── manifest.rs
├── manifest_identity.rs
├── manifest_revision.rs
├── manifest_reader.rs
├── manifest_validation.rs
├── manifest_integrity.rs
│
├── services/
│   ├── mod.rs
│   ├── service_descriptor.rs
│   ├── service_identity.rs
│   ├── service_mount.rs
│   ├── service_capabilities.rs
│   └── service_validation.rs
│
├── endpoints/
│   ├── mod.rs
│   ├── endpoint_descriptor.rs
│   ├── endpoint_method.rs
│   ├── endpoint_scope.rs
│   ├── endpoint_authentication.rs
│   └── endpoint_validation.rs
│
├── validation/
│   ├── mod.rs
│   ├── duplicate_detection.rs
│   ├── ambiguous_route_detection.rs
│   ├── invalid_prefix_detection.rs
│   ├── handler_consistency.rs
│   └── profile_consistency.rs
│
└── compatibility/
    ├── mod.rs
    ├── legacy_manifest.rs
    ├── manifest_migration.rs
    └── compatibility_verification.rs
```

The existing:

```text
gateway/go/config/services.json
```

shall remain the shared manifest source until an approved architectural decision establishes another canonical location.

A second manually maintained Rust service manifest must not be introduced.

### 22\. Proposed service descriptor

A service descriptor should establish the following information:

| Property                   | Purpose                                            |
| -------------------------- | -------------------------------------------------- |
| Service identity           | Stable service reference                           |
| Published prefix           | Client-visible address                             |
| Engine address             | Authoritative handler address                      |
| Prefix stripping           | Address transformation requirement                 |
| Contract revision          | Supported interface revision                       |
| Authentication requirement | Applicable authentication binding                  |
| Scope requirement          | Global, user, organisation or Book scope           |
| Deployment capability      | Whether the installation supports the service      |
| Transport capability       | Supported request mechanisms                       |
| Operation semantics        | Read, mutation, stream or other declared operation |
| Resource profile           | Applicable transport resource budgets              |
| Compatibility aliases      | Explicitly supported historical addresses          |

These are proposed extensions, not claims that every field currently exists in `services.json`.

### PART X — Service registry

### 23\. Service discovery and registration

```text
src/registry/
├── mod.rs
├── service_registry.rs
├── endpoint_registry.rs
├── operation_registry.rs
├── protocol_registry.rs
├── handler_registry_binding.rs
├── capability_registry_binding.rs
├── registry_revision.rs
├── registry_validation.rs
└── registry_verification.rs
```

Gateway shall consume the authoritative service catalogue.

It shall not establish a competing business capability catalogue.

Adding a new domain should require registration of its approved interfaces rather than modification of numerous Gateway algorithms.

### PART XI — Addressing

### 24\. Comprehensive addressing architecture

```text
src/addressing/
├── mod.rs
├── address.rs
├── published_address.rs
├── engine_address.rs
├── address_context.rs
│
├── parsing/
│   ├── mod.rs
│   ├── uri_parser.rs
│   ├── path_parser.rs
│   ├── segment_parser.rs
│   ├── query_parser.rs
│   └── authority_parser.rs
│
├── validation/
│   ├── mod.rs
│   ├── path_validation.rs
│   ├── segment_validation.rs
│   ├── percent_encoding_validation.rs
│   ├── identifier_validation.rs
│   ├── ambiguity_detection.rs
│   └── address_validation.rs
│
├── matching/
│   ├── mod.rs
│   ├── exact_match.rs
│   ├── segment_match.rs
│   ├── longest_prefix_match.rs
│   ├── method_match.rs
│   └── mount_match.rs
│
├── rewriting/
│   ├── mod.rs
│   ├── prefix_stripping.rs
│   ├── prefix_preservation.rs
│   ├── query_preservation.rs
│   ├── alias_rewriting.rs
│   └── rewrite_validation.rs
│
└── compatibility/
    ├── mod.rs
    ├── mount_facade.rs
    ├── engine_path_facade.rs
    └── legacy_address_mapping.rs
```

### 25\. Addressing invariants

The existing whole-segment matching behaviour shall be preserved.

| Published request           | Expected behaviour                  |
| --------------------------- | ----------------------------------- |
| /book-sync/books            | Approved transformation to /books   |
| /book-sync                  | Approved transformation to /        |
| /audit/controls             | Match the /audit mount              |
| /audition                   | Must not match /audit               |
| Unknown address             | Reject unless explicitly registered |
| Invalid encoded address     | Reject                              |
| Ambiguous address           | Reject                              |
| Unavailable profile address | Reject                              |

Security decisions and final dispatch must use the same validated interpretation of the request address.

### PART XII — Routing

### 26\. Semantic routing

```text
src/routing/
├── mod.rs
├── route.rs
├── route_identity.rs
├── route_context.rs
├── route_requirement.rs
├── route_resolution.rs
│
├── matching/
│   ├── mod.rs
│   ├── service_match.rs
│   ├── endpoint_match.rs
│   ├── operation_match.rs
│   ├── method_match.rs
│   └── version_match.rs
│
├── resolution/
│   ├── mod.rs
│   ├── local_route.rs
│   ├── remote_route_binding.rs
│   ├── engine_native_route.rs
│   ├── alias_resolution.rs
│   └── unavailable_route.rs
│
├── dispatch/
│   ├── mod.rs
│   ├── dispatch_request.rs
│   ├── handler_binding.rs
│   ├── local_dispatch.rs
│   ├── remote_dispatch_binding.rs
│   └── dispatch_receipt.rs
│
└── verification/
    ├── mod.rs
    ├── route_consistency.rs
    ├── route_coverage.rs
    ├── route_ambiguity.rs
    └── routing_conformance.rs
```

The engine remains authoritative for operation handlers.

Gateway owns the mapping from approved published interfaces to those handlers.

### PART XIII — Deployment profiles

### 27\. Profile-aware service admission

```text
src/profiles/
├── mod.rs
├── deployment_profile.rs
├── profile_identity.rs
├── profile_revision.rs
├── profile_capability_binding.rs
├── profile_service_binding.rs
├── profile_validation.rs
│
├── resolution/
│   ├── mod.rs
│   ├── served_services.rs
│   ├── unserved_services.rs
│   ├── served_endpoints.rs
│   └── profile_route_resolution.rs
│
└── enforcement/
    ├── mod.rs
    ├── service_availability_guard.rs
    ├── endpoint_availability_guard.rs
    ├── profile_restriction.rs
    └── profile_verification.rs
```

The existing `mounts_for()` and `mounts_without()` behaviour shall be expanded.

Gateway must distinguish the following:

* Whether a component is installed.

* Whether an endpoint is available.

* Whether the current Book supports the operation.

* Whether the user is commercially entitled to it.

* Whether the user is authorised to perform it.

These are separate decisions owned by different components.

### PART XIV — Request processing

### 28\. Request model

```text
src/requests/
├── mod.rs
├── request.rs
├── request_identity.rs
├── request_context.rs
├── request_metadata.rs
├── request_origin.rs
├── request_method.rs
├── request_deadline.rs
├── request_cancellation.rs
│
├── headers/
│   ├── mod.rs
│   ├── header_parser.rs
│   ├── header_validation.rs
│   ├── duplicate_headers.rs
│   ├── reserved_headers.rs
│   └── header_sanitisation.rs
│
├── body/
│   ├── mod.rs
│   ├── body_metadata.rs
│   ├── content_type.rs
│   ├── body_reader.rs
│   ├── streaming_body.rs
│   ├── body_budget.rs
│   └── body_validation.rs
│
└── validation/
    ├── mod.rs
    ├── structural_validation.rs
    ├── protocol_validation.rs
    ├── request_consistency.rs
    └── request_validation.rs
```

Gateway shall validate transport structure.

Wire shall validate canonical message representation.

Application and domain components shall validate business meaning.

### PART XV — Request admission pipeline

### 29\. Canonical processing sequence

* Receive request through an approved transport.

* Apply preliminary transport resource protections.

* Remove untrusted internal authority headers.

* Validate and resolve the published address.

* Resolve endpoint authentication requirements.

* Obtain authoritative authentication evidence.

* Resolve organisation and Book scope.

* Obtain applicable security and access decisions.

* Check deployment capabilities and applicable entitlements.

* Enforce admission budgets and outstanding obligations.

* Bind trusted request context.

* Dispatch to the authoritative application handler.

* Return the actual operation outcome.

* Record appropriate transport and access evidence.

### 30\. Admission infrastructure

```text
src/admission/
├── mod.rs
├── admission_request.rs
├── admission_context.rs
├── admission_requirement.rs
├── admission_decision.rs
├── admission_pipeline.rs
├── admission_receipt.rs
│
├── stages/
│   ├── mod.rs
│   ├── transport_admission.rs
│   ├── address_admission.rs
│   ├── authentication_admission.rs
│   ├── scope_admission.rs
│   ├── security_admission.rs
│   ├── capability_admission.rs
│   ├── entitlement_admission.rs
│   ├── resource_admission.rs
│   └── dispatch_admission.rs
│
└── outcomes/
    ├── mod.rs
    ├── admitted.rs
    ├── refused.rs
    ├── challenge_required.rs
    ├── approval_required.rs
    ├── unavailable.rs
    └── indeterminate.rs
```

An indeterminate security decision shall not be converted into permission.

### PART XVI — Authentication

### 31\. Platform Identity integration

```text
src/authentication/
├── mod.rs
├── authentication_context.rs
├── authentication_requirement.rs
├── authentication_evidence_binding.rs
│
├── extraction/
│   ├── mod.rs
│   ├── authorization_header.rs
│   ├── bearer_extraction.rs
│   ├── session_reference.rs
│   ├── credential_reference.rs
│   └── authentication_input_validation.rs
│
├── verification/
│   ├── mod.rs
│   ├── token_verification_binding.rs
│   ├── session_verification_binding.rs
│   ├── device_verification_binding.rs
│   ├── service_verification_binding.rs
│   └── authentication_freshness.rs
│
├── challenges/
│   ├── mod.rs
│   ├── authentication_challenge.rs
│   ├── step_up_binding.rs
│   └── challenge_response_binding.rs
│
└── outcomes/
    ├── mod.rs
    ├── authenticated.rs
    ├── unauthenticated.rs
    ├── expired.rs
    ├── revoked.rs
    └── verification_unavailable.rs
```

Gateway shall support authentication evidence from the authoritative Platform Identity crate.

It shall not issue tokens, verify passwords independently or implement its own MFA system.

### 32\. Supported principal categories

| Principal           | Authentication authority          |
| ------------------- | --------------------------------- |
| Human user          | Platform Identity                 |
| Device              | Platform Identity                 |
| Service             | Platform Identity                 |
| Workload            | Platform Identity                 |
| Automation          | Platform Identity                 |
| Federated principal | Approved identity federation      |
| Anonymous request   | Explicit public endpoint contract |

Economic or legal identity verification remains with Domain Identity.

### PART XVII — Public endpoints

### 33\. Explicit public route contracts

```text
src/public_access/
├── mod.rs
├── public_endpoint.rs
├── public_endpoint_registry.rs
├── public_method_binding.rs
├── public_route_validation.rs
├── anonymous_context.rs
├── public_resource_budget.rs
├── public_response_policy.rs
└── public_access_verification.rs
```

The existing broad `OPEN` prefix array shall be replaced through a controlled compatibility migration.

Public endpoints may include approved authentication initiation, limited health information and explicitly published documentation.

However:

* Public authentication initiation does not make all Identity operations public.

* Public health checks do not expose confidential operational details.

* Public documentation does not grant access to the documented operations.

* Public requests must still undergo reserved-header sanitisation and transport validation.

### PART XVIII — Trusted request context

### 34\. Authoritative request identity

```text
src/context/
├── mod.rs
├── request_context.rs
├── principal_context.rs
├── device_context.rs
├── workload_context.rs
├── deployment_context.rs
├── service_context.rs
├── operation_context.rs
├── authority_context.rs
├── scope_context.rs
├── temporal_context.rs
├── correlation_context.rs
├── context_validation.rs
└── context_binding.rs
```

The canonical request context shall distinguish:

```text
Authenticated principal
Requested operation
Authorised operation
Requested organisation
Authoritative organisation
Requested Book
Authoritative Book
Authentication evidence
Security decision reference
Applicable obligations
Authority revision
Request identity
Operation identity
Execution deadline
```

A client-supplied value is not authoritative merely because it is contained in an HTTP header.

### 35\. Header trust boundary

```text
src/header_security/
├── mod.rs
├── reserved_header_registry.rs
├── caller_header_removal.rs
├── authority_header_removal.rs
├── forwarded_header_validation.rs
├── trusted_context_injection.rs
├── duplicate_authority_detection.rs
├── internal_header_binding.rs
└── header_security_verification.rs
```

Existing headers such as:

```text
X-User-Id
X-Username
X-User-Role
X-User-Permissions
X-Book-Id
X-Book-Role
X-Book-Tier
```

must be classified according to whether they are untrusted requests for context or trusted downstream authority evidence.

For example, a client may request a Book through `X-Book-Id`, but it must not establish its own Book role.

Where the engine operates in the same process, typed request extensions are preferable to using ordinary HTTP headers as authority.

### PART XIX — Book and organisation scope

### 36\. Scope resolution

```text
src/scoping/
├── mod.rs
├── requested_scope.rs
├── authoritative_scope.rs
├── scope_requirement.rs
├── scope_resolution.rs
│
├── user/
│   ├── mod.rs
│   ├── user_scope.rs
│   └── user_scope_binding.rs
│
├── organisation/
│   ├── mod.rs
│   ├── organisation_scope.rs
│   ├── organisation_authority_binding.rs
│   └── organisation_scope_validation.rs
│
├── book/
│   ├── mod.rs
│   ├── book_scope.rs
│   ├── book_reference_extraction.rs
│   ├── book_authority_binding.rs
│   ├── book_membership_binding.rs
│   ├── book_scope_consistency.rs
│   └── book_scope_validation.rs
│
└── enforcement/
    ├── mod.rs
    ├── missing_scope.rs
    ├── conflicting_scope.rs
    ├── unauthorised_scope.rs
    ├── scope_freshness.rs
    └── scope_verification.rs
```

### 37\. Tenancy integration

Tenancy shall remain authoritative for organisation and Book access.

Gateway must not maintain a separate membership database or establish an alternative access rule.

Book membership alone does not necessarily authorise every operation within that Book.

A viewer and a treasurer may both have access to a Book while possessing substantially different operational permissions.

### 38\. Scope consistency

Where the same Book identity appears in a request header, URL, query parameter or decoded message, all applicable representations must agree.

A conflicting Book identity shall result in refusal.

The application handler and Database adapter must receive the same authoritative scope.

### PART XX — Security integration

### 39\. Zero-trust request enforcement

```text
src/security_binding/
├── mod.rs
├── gateway_security_context.rs
├── security_evidence_binding.rs
├── security_decision_binding.rs
├── security_requirement_binding.rs
│
├── enforcement/
│   ├── mod.rs
│   ├── request_enforcement.rs
│   ├── operation_enforcement.rs
│   ├── scope_enforcement.rs
│   ├── response_enforcement.rs
│   └── stream_enforcement.rs
│
├── obligations/
│   ├── mod.rs
│   ├── obligation_binding.rs
│   ├── approval_binding.rs
│   ├── step_up_binding.rs
│   ├── disclosure_binding.rs
│   └── obligation_completion_binding.rs
│
├── revocation/
│   ├── mod.rs
│   ├── authority_revision_binding.rs
│   ├── revocation_evidence_binding.rs
│   ├── stale_authority_detection.rs
│   └── active_connection_restriction.rs
│
└── evidence/
    ├── mod.rs
    ├── access_attempt_binding.rs
    ├── admission_evidence.rs
    ├── refusal_evidence.rs
    └── security_evidence_verification.rs
```

The expanded `domains/security/` implementation previously discussed shall be reused.

Gateway shall not duplicate its security policy, risk, classification, approval, delegation, cryptographic, incident-response or recovery systems.

The exact interfaces of the unpublished Security implementation must be reconciled before these bindings are implemented.

### 40\. Security decision semantics

| Authoritative decision | Gateway behaviour                                                |
| ---------------------- | ---------------------------------------------------------------- |
| Permit                 | Continue if all other requirements are satisfied                 |
| Deny                   | Refuse                                                           |
| Approval required      | Bind to the authoritative approval process                       |
| Step-up required       | Return the applicable authentication challenge                   |
| Indeterminate          | Refuse or report unavailable authority                           |
| Not applicable         | Continue only where the operation contract explicitly permits it |

An approval requirement shall never be treated as an already granted approval.

### PART XXI — Access control

### 41\. RBAC and ABAC bindings

```text
src/access_control_binding/
├── mod.rs
├── operation_resource_binding.rs
├── operation_action_binding.rs
├── principal_attribute_binding.rs
├── resource_attribute_binding.rs
├── role_evidence_binding.rs
├── authorisation_request_binding.rs
├── authorisation_result_binding.rs
└── access_control_verification.rs
```

Gateway translates transport operations into authoritative resource and action references.

It shall not define a second permission vocabulary where one already exists.

Security, RBAC and ABAC determine the applicable decisions.

### PART XXII — Capabilities and entitlements

### 42\. Capability admission

```text
src/capabilities/
├── mod.rs
├── deployment_capability_binding.rs
├── service_capability_binding.rs
├── book_capability_binding.rs
├── protocol_capability_binding.rs
├── operation_capability_binding.rs
├── capability_resolution.rs
└── capability_verification.rs
```

### 43\. Commercial entitlement binding

```text
src/entitlement_binding/
├── mod.rs
├── entitlement_context.rs
├── entitlement_requirement.rs
├── book_entitlement_binding.rs
├── entitlement_decision_binding.rs
├── entitlement_freshness.rs
└── entitlement_verification.rs
```

Gateway shall enforce applicable entitlements without becoming a subscription-management system.

For example, the Personal Basic policy excluding budgeting and financial analysis shall be established by Monetization and Book capabilities, not hardcoded independently into Gateway.

### PART XXIII — Transport architecture

### 44\. Transport interfaces

```text
src/transports/
├── mod.rs
├── transport.rs
├── transport_context.rs
├── transport_capabilities.rs
├── transport_registry.rs
│
├── http/
├── websocket/
├── streaming/
├── local/
├── ipc/
└── remote_binding/
```

The existing HTTP/Axum interface is the implementation baseline.

IPC and additional transport mechanisms are proposed capabilities requiring approved contracts and implementation evidence.

### 45\. HTTP

```text
src/transports/http/
├── mod.rs
├── http_adapter.rs
├── http_request.rs
├── http_response.rs
├── method_binding.rs
├── status_binding.rs
├── header_binding.rs
├── body_binding.rs
├── content_negotiation.rs
├── connection_context.rs
├── cancellation_binding.rs
└── http_verification.rs
```

HTTP semantics must remain separate from financial and operational semantics.

An HTTP success response must not misrepresent an uncommitted financial operation as committed.

### 46\. WebSocket

```text
src/transports/websocket/
├── mod.rs
├── websocket_adapter.rs
├── upgrade_request.rs
├── upgrade_validation.rs
├── connection_identity.rs
├── connection_context.rs
├── authentication_binding.rs
├── subscription_authority_binding.rs
├── message_admission.rs
├── authority_refresh.rs
├── connection_budget.rs
├── backpressure_binding.rs
├── close_binding.rs
└── websocket_verification.rs
```

Events shall own subscription semantics and event publication.

Gateway shall own connection admission and transport-boundary enforcement.

A WebSocket connection established while a user was authorised must not retain unlimited authority after that authority is revoked.

### 47\. Streaming

```text
src/transports/streaming/
├── mod.rs
├── stream_request.rs
├── stream_response.rs
├── stream_identity.rs
├── stream_context.rs
├── stream_admission.rs
├── stream_reader.rs
├── stream_writer.rs
├── stream_cancellation.rs
├── stream_deadline.rs
├── stream_budget.rs
├── backpressure_binding.rs
└── streaming_verification.rs
```

Streaming shall support applicable document uploads, Book transfers, OCR+ input, large reports, database exports and synchronisation exchanges.

Gateway shall not require an entire large payload to be held in memory.

### 48\. Local and embedded transport

```text
src/transports/local/
├── mod.rs
├── local_adapter.rs
├── local_request.rs
├── local_response.rs
├── in_process_dispatch.rs
├── local_authority_binding.rs
├── local_scope_binding.rs
├── local_resource_binding.rs
└── local_transport_verification.rs
```

Local execution shall preserve the same applicable authentication and authorisation requirements as network execution.

An in-process call is not automatically authorised.

### 49\. Interprocess communication

```text
src/transports/ipc/
├── mod.rs
├── ipc_adapter.rs
├── ipc_endpoint.rs
├── peer_identity_binding.rs
├── operating_system_authority_binding.rs
├── ipc_request.rs
├── ipc_response.rs
├── ipc_resource_budget.rs
└── ipc_verification.rs
```

This subsystem may support approved local-runtime communication mechanisms.

Operating-system identity shall be bound to authoritative Vimbai identity and security requirements rather than treated as unrestricted application authority.

### PART XXIV — Axum and Tower integration

### 50\. Existing framework preservation

```text
src/frameworks/
├── mod.rs
│
├── axum/
│   ├── mod.rs
│   ├── gateway_middleware.rs
│   ├── state_binding.rs
│   ├── request_extensions.rs
│   ├── request_conversion.rs
│   ├── response_conversion.rs
│   ├── router_binding.rs
│   ├── websocket_binding.rs
│   └── middleware_verification.rs
│
└── tower/
    ├── mod.rs
    ├── gateway_layer.rs
    ├── gateway_service.rs
    ├── service_readiness.rs
    ├── service_dispatch.rs
    ├── backpressure_binding.rs
    └── service_verification.rs
```

The existing Axum and Tower dependencies shall remain until there is an evidence-based reason to replace them.

Gateway semantics should not be unnecessarily tied to a specific middleware framework.

### PART XXV — Wire integration

### 51\. Serialization boundary

```text
src/wire_binding/
├── mod.rs
├── request_envelope_binding.rs
├── response_envelope_binding.rs
├── contract_version_binding.rs
├── content_type_binding.rs
├── message_validation_binding.rs
├── error_envelope_binding.rs
├── streaming_message_binding.rs
└── wire_conformance.rs
```

Wire owns canonical serialization.

Gateway shall not implement independent decimal encoding, currency conversion, financial rounding or domain schemas.

Exact monetary values must survive transport without conversion to binary floating-point numbers.

### PART XXVI — API versioning

### 52\. Interface compatibility

```text
src/versioning/
├── mod.rs
├── api_version.rs
├── contract_revision.rs
├── version_resolution.rs
├── version_negotiation.rs
├── supported_versions.rs
├── compatibility_binding.rs
├── deprecated_endpoint.rs
├── migration_notice.rs
└── version_verification.rs
```

Existing published endpoints shall not be arbitrarily renamed.

Historical aliases may be retained through explicit compatibility contracts.

Unsupported versions shall produce clear errors rather than silently changing the meaning of a request.

### PART XXVII — API discovery

### 53\. Published interface discovery

```text
src/discovery/
├── mod.rs
├── service_discovery_binding.rs
├── endpoint_discovery_binding.rs
├── capability_discovery_binding.rs
├── contract_discovery_binding.rs
├── profile_discovery.rs
├── discovery_visibility.rs
└── discovery_verification.rs
```

### 54\. API documentation

```text
src/api_documentation/
├── mod.rs
├── openapi_binding.rs
├── documentation_registry_binding.rs
├── documentation_route.rs
├── documentation_visibility.rs
├── contract_consistency.rs
└── documentation_verification.rs
```

Gateway shall expose authoritative API documentation generated from approved contracts.

It shall not manually maintain another independent description of every domain endpoint.

### PART XXVIII — Request and response envelopes

### 55\. Response handling

```text
src/responses/
├── mod.rs
├── response.rs
├── response_context.rs
├── response_metadata.rs
├── response_status.rs
├── response_headers.rs
├── response_body.rs
├── response_stream.rs
├── response_correlation.rs
├── response_disclosure_binding.rs
├── response_validation.rs
└── response_verification.rs
```

Gateway shall accurately distinguish:

| Outcome     | Meaning                                     |
| ----------- | ------------------------------------------- |
| Accepted    | Request received for processing             |
| Pending     | Operation not yet completed                 |
| Committed   | Authoritative commitment established        |
| Rejected    | Operation refused                           |
| Conflict    | Authoritative state conflicts with request  |
| Unavailable | Required component cannot currently serve   |
| Uncertain   | Final operation outcome not yet established |
| Partial     | Explicitly supported incomplete result      |

These meanings must originate from authoritative application and persistence outcomes.

Gateway shall not invent success.

### PART XXIX — Idempotency

### 56\. Transport-level idempotency binding

```text
src/idempotency_binding/
├── mod.rs
├── idempotency_key_extraction.rs
├── operation_identity_binding.rs
├── request_fingerprint_binding.rs
├── operation_scope_binding.rs
├── duplicate_request_binding.rs
├── conflicting_request_binding.rs
├── existing_outcome_binding.rs
├── uncertain_outcome_binding.rs
└── idempotency_verification.rs
```

Gateway extracts and validates operation identities.

Database provides durable operation identity enforcement.

Application and Ledger Core determine the authoritative business outcome.

A Gateway restart must not cause the same financial operation to be committed again.

### PART XXX — Retry infrastructure

### 57\. Safe retry behaviour

```text
src/retry/
├── mod.rs
├── retry_context.rs
├── retry_requirement.rs
├── retry_eligibility.rs
├── retry_budget.rs
├── retry_delay_binding.rs
├── retry_deadline.rs
├── operation_semantics_binding.rs
├── idempotency_requirement.rs
├── uncertain_commit_guard.rs
└── retry_verification.rs
```

Gateway shall not automatically retry every failed request.

| Situation                                     | Required behaviour             |
| --------------------------------------------- | ------------------------------ |
| Read operation fails before completion        | Eligible bounded retry         |
| Mutation rejected before execution            | Retry only if contract permits |
| Financial commitment acknowledged             | Return existing outcome        |
| Connection lost during financial commitment   | Reconcile uncertain outcome    |
| Changed request using same operation identity | Reject conflict                |
| Authentication failure                        | No automatic bypass            |
| Security refusal                              | No automatic bypass            |

General retry scheduling shall reuse Runtime where applicable.

### PART XXXI — Timeouts and cancellation

### 58\. Deadline propagation

```text
src/deadlines/
├── mod.rs
├── request_deadline.rs
├── deadline_validation.rs
├── deadline_propagation.rs
├── downstream_budget.rs
├── timeout_classification.rs
└── deadline_verification.rs

src/cancellation/
├── mod.rs
├── cancellation_context.rs
├── client_disconnect.rs
├── cancellation_propagation.rs
├── stream_cancellation.rs
├── shutdown_cancellation.rs
├── commitment_boundary_binding.rs
└── cancellation_verification.rs
```

A client disconnect does not establish that a financial transaction was rolled back.

Cancellation shall respect the authoritative commitment boundary.

### PART XXXII — Rate limiting

### 59\. Gateway admission budgets

```text
src/rate_limiting/
├── mod.rs
├── rate_limit_context.rs
├── rate_limit_policy_binding.rs
├── rate_limit_key.rs
├── rate_limit_decision.rs
│
├── dimensions/
│   ├── mod.rs
│   ├── principal_dimension.rs
│   ├── device_dimension.rs
│   ├── organisation_dimension.rs
│   ├── book_dimension.rs
│   ├── endpoint_dimension.rs
│   └── anonymous_dimension.rs
│
├── enforcement/
│   ├── mod.rs
│   ├── request_admission.rs
│   ├── concurrency_admission.rs
│   ├── stream_admission.rs
│   └── retry_after_binding.rs
│
└── verification/
    ├── mod.rs
    ├── fairness_verification.rs
    ├── isolation_verification.rs
    └── rate_limit_conformance.rs
```

The existing Go rate-limiting implementation shall be reconciled with this contract.

Rate limits are operational protections, not arbitrary limits on the total number of transactions, Books or documents a user may own.

Limits shall be configurable, resource-aware and appropriately isolated.

### PART XXXIII — Resource protection

### 60\. Adaptive Gateway resources

```text
src/resources/
├── mod.rs
├── gateway_resource_context.rs
├── resource_budget.rs
├── resource_usage.rs
│
├── requests/
│   ├── mod.rs
│   ├── header_budget.rs
│   ├── body_budget.rs
│   ├── request_complexity_budget.rs
│   └── request_concurrency_budget.rs
│
├── connections/
│   ├── mod.rs
│   ├── connection_budget.rs
│   ├── idle_connection_budget.rs
│   └── stream_connection_budget.rs
│
├── memory/
│   ├── mod.rs
│   ├── buffer_budget.rs
│   ├── streaming_memory_budget.rs
│   └── memory_pressure_binding.rs
│
└── workloads/
    ├── mod.rs
    ├── workload_admission.rs
    ├── tenant_fairness.rs
    ├── overload_protection.rs
    └── backpressure_binding.rs
```

The Gateway must support low-resource mobile devices as well as enterprise deployments.

It shall not require enterprise-sized connection pools, buffers or worker allocations on a smartphone.

### PART XXXIV — Reliability

### 61\. Gateway reliability infrastructure

```text
src/reliability/
├── mod.rs
├── reliability_context.rs
├── failure_classification.rs
├── downstream_availability.rs
│
├── circuit_breaker/
│   ├── mod.rs
│   ├── breaker_state.rs
│   ├── breaker_policy_binding.rs
│   ├── breaker_admission.rs
│   ├── recovery_probe.rs
│   └── breaker_verification.rs
│
├── isolation/
│   ├── mod.rs
│   ├── service_isolation.rs
│   ├── tenant_isolation.rs
│   ├── connection_isolation.rs
│   └── workload_isolation.rs
│
└── recovery/
    ├── mod.rs
    ├── downstream_recovery.rs
    ├── connection_recovery.rs
    ├── uncertain_request_binding.rs
    └── reliability_verification.rs
```

General circuit-breaker and workload-management mechanisms should be reused from Runtime if already available.

Gateway shall retain only transport-specific admission and failure handling.

### 62\. Failure isolation

| Failure                              | Required outcome                                |
| ------------------------------------ | ----------------------------------------------- |
| Transport domain unavailable         | Accounting may remain available                 |
| External integration unavailable     | Local Book operations remain available          |
| One organisation overloaded          | Unrelated organisations protected               |
| Authentication authority unavailable | Protected requests fail safely                  |
| Membership authority unavailable     | No fabricated membership                        |
| Event broker unavailable             | Committed financial operation remains committed |
| Webhook delivery fails               | No financial rollback                           |
| Database unavailable                 | Accurate unavailable or uncertain outcome       |
| Gateway configuration invalid        | Safe startup refusal or restriction             |

Complete physical failure isolation depends on deployment topology, not Gateway alone.

### PART XXXV — Concurrency

### 63\. Concurrent request processing

```text
src/concurrency/
├── mod.rs
├── request_concurrency.rs
├── connection_concurrency.rs
├── admission_coordination.rs
├── tenant_concurrency_budget.rs
├── service_concurrency_budget.rs
├── configuration_snapshot.rs
├── authority_snapshot_binding.rs
├── stream_coordination.rs
└── concurrency_verification.rs
```

Gateway shall support concurrent requests across users, Books, organisations and services.

It shall not introduce a global lock that unnecessarily serialises independent Vimbai operations.

Financial transaction isolation remains the responsibility of Database and Ledger Core integration.

### PART XXXVI — Distributed Gateway

### 64\. Distributed deployment bindings

```text
src/distributed/
├── mod.rs
├── distributed_gateway_context.rs
│
├── discovery/
│   ├── mod.rs
│   ├── service_location_binding.rs
│   ├── instance_registry_binding.rs
│   └── discovery_freshness.rs
│
├── routing/
│   ├── mod.rs
│   ├── deployment_route.rs
│   ├── organisation_route_binding.rs
│   ├── book_route_binding.rs
│   ├── healthy_instance_binding.rs
│   └── distributed_route_verification.rs
│
├── trust/
│   ├── mod.rs
│   ├── workload_identity_binding.rs
│   ├── trusted_peer_binding.rs
│   ├── authority_epoch_binding.rs
│   └── distributed_trust_verification.rs
│
└── availability/
    ├── mod.rs
    ├── failover_binding.rs
    ├── load_distribution_binding.rs
    ├── draining_binding.rs
    └── availability_verification.rs
```

The Rust Gateway shall not independently implement a distributed consensus system, service mesh or cluster scheduler.

Deployment infrastructure and Runtime shall provide their authoritative mechanisms.

### PART XXXVII — Federation

### 65\. Sovereign deployment communication

```text
src/federation_binding/
├── mod.rs
├── federated_request_context.rs
├── deployment_identity_binding.rs
├── federated_principal_binding.rs
├── trust_evidence_binding.rs
├── federated_service_reference.rs
├── federated_scope_binding.rs
├── authorised_exchange_binding.rs
├── jurisdiction_policy_binding.rs
└── federation_verification.rs
```

Independent Vimbai deployments shall be able to exchange authorised requests without requiring a central Vimbai-operated service.

Federation must not imply unrestricted trust between organisations.

### PART XXXVIII — Offline-first operation

### 66\. Local Gateway infrastructure

```text
src/offline_binding/
├── mod.rs
├── offline_gateway_context.rs
├── local_capability_binding.rs
├── local_identity_binding.rs
├── delegated_authority_binding.rs
├── offline_scope_binding.rs
├── offline_operation_admission.rs
├── unavailable_remote_operation.rs
├── pending_operation_binding.rs
├── reconnection_binding.rs
└── offline_gateway_verification.rs
```

An offline installation must remain capable of performing locally supported and authorised operations.

Operations requiring unavailable external authority must be refused, deferred or marked provisional according to their authoritative contracts.

Gateway shall not independently determine synchronisation conflicts or merge financial histories.

### PART XXXIX — Transport security

### 67\. Protected communication

```text
src/transport_security/
├── mod.rs
├── transport_security_context.rs
├── transport_policy_binding.rs
│
├── tls/
│   ├── mod.rs
│   ├── tls_configuration_binding.rs
│   ├── certificate_reference.rs
│   ├── peer_verification_binding.rs
│   ├── mutual_tls_binding.rs
│   └── tls_verification.rs
│
├── browser/
│   ├── mod.rs
│   ├── origin_validation.rs
│   ├── cors_policy_binding.rs
│   ├── csrf_protection_binding.rs
│   └── browser_security_headers.rs
│
├── proxy/
│   ├── mod.rs
│   ├── trusted_proxy_binding.rs
│   ├── forwarded_address_validation.rs
│   ├── hop_by_hop_header_handling.rs
│   └── proxy_trust_verification.rs
│
└── validation/
    ├── mod.rs
    ├── protocol_consistency.rs
    ├── request_framing_validation.rs
    ├── unsafe_header_detection.rs
    └── transport_security_verification.rs
```

Security establishes applicable cryptographic and transport policies.

Gateway enforces those policies through established transport implementations.

It must not implement its own cryptographic algorithms.

### PART XL — Privacy

### 68\. Request-boundary privacy

```text
src/privacy_binding/
├── mod.rs
├── request_classification_binding.rs
├── response_classification_binding.rs
├── disclosure_policy_binding.rs
├── sensitive_header_redaction.rs
├── sensitive_query_redaction.rs
├── sensitive_body_handling.rs
├── diagnostic_redaction.rs
├── data_minimisation_binding.rs
└── privacy_verification.rs
```

Gateway logs must not expose:

* Authentication tokens.

* Passwords or recovery credentials.

* Encryption keys.

* Confidential financial documents.

* Unnecessary personal information.

* Sensitive Book contents.

* Protected commercial records.

Request-body logging shall not be enabled indiscriminately.

### PART XLI — Documents integration

### 69\. Universal document transport

```text
src/document_binding/
├── mod.rs
├── document_operation_binding.rs
├── document_scope_binding.rs
├── document_upload_binding.rs
├── document_download_binding.rs
├── document_stream_binding.rs
├── document_revision_reference.rs
├── attachment_transfer_binding.rs
├── document_disclosure_binding.rs
├── document_verification_binding.rs
└── document_transport_verification.rs
```

The Gateway shall support all previously discussed Vimbai document families.

| Document family         | Representative documents                              |
| ----------------------- | ----------------------------------------------------- |
| Sales and commercial    | Quotations, sales orders, price lists                 |
| Procurement             | Requisitions, RFQs, purchase orders                   |
| Accounting              | Journals, trial balances, financial statements        |
| Inventory               | GRNs, bin cards, stocktake sheets, stock transfers    |
| Human resources         | Employee records, contracts, payslips                 |
| Legal                   | Agreements, contracts and legal evidence              |
| Governance              | Minutes, resolutions and constitutions                |
| Taxation                | Tax invoices, returns and assessments                 |
| Banking and treasury    | Bank statements, reconciliations and payment evidence |
| Assets                  | Asset registers and depreciation records              |
| Budgeting               | Budgets, forecasts and revisions                      |
| Manufacturing           | Bills of materials and production orders              |
| Transport and logistics | Waybills, manifests and trip sheets                   |
| Insurance and actuarial | Policies, claims and actuarial assessments            |
| Audit and compliance    | Audit findings and regulatory submissions             |
| Projects                | Project plans and cost statements                     |
| Government              | Public-sector financial and administrative records    |
| Nonprofit and community | Grant records, donations and membership documents     |
| Personal and household  | Receipts, bills and personal records                  |
| General administration  | Forms, certificates and correspondence                |

Gateway shall not contain a separate transport implementation for every document type.

Documents and the respective domains shall register their approved operations using common Gateway contracts.

### 70\. Document lifecycle integration

```text
Create / Import / Scan
          ↓
Classify and validate
          ↓
Review and authorise
          ↓
Domain processing
          ↓
Ledger posting where applicable
          ↓
Issue and distribute
          ↓
Verify and archive
```

Gateway provides authorised access to the applicable operations throughout this lifecycle.

It does not implement the lifecycle itself.

### PART XLII — Books integration

### 71\. Universal Book access

```text
src/book_binding/
├── mod.rs
├── book_operation_binding.rs
├── book_type_capability_binding.rs
├── book_context_binding.rs
├── book_lifecycle_operation_binding.rs
├── book_transfer_binding.rs
├── book_snapshot_binding.rs
├── book_export_binding.rs
├── book_import_binding.rs
├── book_restore_binding.rs
└── book_gateway_verification.rs
```

Gateway shall support all authorised Book types through the same addressing and admission architecture.

These include existing and proposed Personal, Household, Family, Community, Sole Trader, Partnership, Company, Cooperative, Nonprofit, Foundation, Trust, Government and other Book definitions.

Adding a Book type shall not require rewriting Gateway.

### 72\. Encrypted Book formats

| Proposed format | Gateway responsibility                             |
| --------------- | -------------------------------------------------- |
| .vbook          | Authorised streaming transfer of an encrypted Book |
| .vbooks         | Authorised transfer of a Book collection           |
| .vbackup        | Protected backup transfer                          |
| .vdelta         | Authorised change-package exchange                 |
| .vdoc           | Protected document transfer                        |
| .vtemplate      | Authorised template exchange                       |

Gateway shall not decrypt encrypted containers merely to forward them.

Books owns container semantics, Security owns cryptographic requirements and Database supplies consistent persistence streams.

Gateway owns transport admission, resource protection and authorised delivery.

### PART XLIII — Multimodal and OCR+

### 73\. Multimodal transport

```text
src/multimodal_binding/
├── mod.rs
├── multimodal_operation_binding.rs
├── image_upload_binding.rs
├── document_upload_binding.rs
├── audio_stream_binding.rs
├── video_stream_binding.rs
├── capture_session_binding.rs
├── extraction_result_binding.rs
├── migration_input_binding.rs
├── progress_stream_binding.rs
└── multimodal_transport_verification.rs
```

The Gateway shall support approved streaming and upload interfaces for Multimodal and OCR+.

It shall not perform OCR, image interpretation, document classification or extraction.

### PART XLIV — Ledger Core integration

### 74\. Financial request boundary

```text
src/ledger_binding/
├── mod.rs
├── financial_operation_reference.rs
├── financial_request_binding.rs
├── financial_scope_binding.rs
├── financial_authority_binding.rs
├── financial_idempotency_binding.rs
├── financial_commitment_binding.rs
├── financial_outcome_binding.rs
├── uncertain_commitment_binding.rs
└── ledger_gateway_verification.rs
```

### 75\. Financial operation sequence

Gateway

Authenticate, establish scope and admit request

Application

Coordinate authoritative operation

Accounting

Establish applicable financial treatment

Ledger Core

Validate financial commitment

Database

Persist commitment atomically

Application

Return authoritative outcome

Gateway

Transmit accurate response

Gateway shall never:

* Calculate journal entries independently.

* Modify financial amounts during routing.

* Substitute a failed operation with fabricated success.

* Retry uncertain financial commitments as new transactions.

* Override a Ledger Core refusal.

* Directly modify committed ledger records.

### PART XLV — Continuous accounting

### 76\. Continuous financial information access

```text
src/reporting_binding/
├── mod.rs
├── report_operation_binding.rs
├── report_scope_binding.rs
├── as_of_request_binding.rs
├── checkpoint_reference_binding.rs
├── report_stream_binding.rs
├── report_completeness_binding.rs
├── report_disclosure_binding.rs
└── reporting_gateway_verification.rs
```

Users shall be able to request authorised financial statements and reports at any minute, hour, day or year without waiting for accounting-period closure.

Gateway shall preserve the requested reporting context and return authoritative completeness and checkpoint information.

Accounting and Reporting shall calculate the actual statements.

Database shall provide consistent snapshots.

### PART XLVI — Inventory integration

### 77\. Inventory operations

Gateway shall support registered operations for:

| Operation family          | Gateway contribution                    |
| ------------------------- | --------------------------------------- |
| Stock receipt             | Authorised request admission            |
| Stock issue               | Scope and operation binding             |
| Stock reservation         | Idempotency and concurrency context     |
| Stock transfer            | Authorised dispatch                     |
| Stocktake                 | Consistent request and snapshot context |
| Batch and serial tracking | Protected retrieval                     |
| Inventory valuation       | Authorised reporting access             |
| Inventory documents       | Streaming and protected document access |

Inventory shall determine stock availability, movement validity, reservation eligibility and applicable cost-layer rules.

Gateway shall not calculate stock balances.

### PART XLVII — Catalogue and Transport

### 78\. Catalogue interfaces

Gateway shall support registered product and service operations, catalogue searches, variants, price revisions, commercial relationships and associated documents.

Catalogue shall remain authoritative for product and service definitions.

### 79\. Transport interfaces

Gateway shall support approved operations for:

```text
Transport operators
Vehicles
Trips
Routes
Passengers
Freight
Tickets
Waybills
Manifests
Delivery evidence
Custody records
Fuel consumption
Maintenance references
Transport cost reports
```

Transport owns the applicable operational rules.

Gateway owns the transport of requests to those operations, not the transportation business itself.

### PART XLVIII — Events and real-time communication

### 80\. Event transport binding

```text
src/event_binding/
├── mod.rs
├── event_operation_binding.rs
├── event_stream_binding.rs
├── subscription_request_binding.rs
├── subscription_authority_binding.rs
├── subscription_context.rs
├── event_cursor_binding.rs
├── event_resume_binding.rs
├── event_disclosure_binding.rs
└── event_transport_verification.rs
```

Gateway shall not become an event broker.

Platform Events owns event identities, publication, subscriptions and applicable delivery semantics.

Gateway owns transport connection admission and protected event-stream delivery.

### PART XLIX — Webhooks

### 81\. Webhook ingress and administration

```text
src/webhook_binding/
├── mod.rs
├── webhook_operation_binding.rs
├── webhook_ingress_binding.rs
├── webhook_signature_evidence_binding.rs
├── webhook_payload_binding.rs
├── webhook_endpoint_scope.rs
├── webhook_administration_binding.rs
└── webhook_gateway_verification.rs
```

Gateway may expose approved webhook-receiving and webhook-administration interfaces.

Platform Webhooks and Integrations remain authoritative for external delivery, provider-specific verification and exchange semantics.

### PART L — Integrations

### 82\. External system interfaces

```text
src/integration_binding/
├── mod.rs
├── external_operation_binding.rs
├── connector_operation_binding.rs
├── external_principal_binding.rs
├── provider_reference_binding.rs
├── external_request_binding.rs
├── external_response_binding.rs
├── external_stream_binding.rs
├── integration_scope_binding.rs
└── integration_gateway_verification.rs
```

Gateway shall support authorised access to integration operations involving accounting systems, ERP systems, banks, mobile money providers, tax authorities, inventory systems, transportation systems and other external services.

It shall not implement provider-specific connectors.

Vimbai's Gateway shall not become a money transfer network or take custody of user funds.

### PART LI — GraphQL

### 83\. GraphQL interface binding

```text
src/graphql_binding/
├── mod.rs
├── graphql_endpoint_binding.rs
├── graphql_request_binding.rs
├── graphql_authentication_binding.rs
├── graphql_scope_binding.rs
├── graphql_complexity_budget.rs
├── graphql_operation_binding.rs
├── graphql_response_binding.rs
└── graphql_gateway_verification.rs
```

The existing `platform/integrations/src/graphql.rs` implementation must be reconciled before introducing new GraphQL functionality.

Gateway shall not introduce a competing GraphQL parser, financial query engine or mutation implementation.

The final ownership of GraphQL execution requires an explicit architectural decision if existing responsibilities overlap.

### PART LII — Database integration

### 84\. Persistence boundary

```text
src/database_binding/
├── mod.rs
├── storage_scope_reference.rs
├── operation_identity_binding.rs
├── commitment_receipt_binding.rs
├── storage_failure_binding.rs
├── uncertain_commitment_binding.rs
└── database_gateway_verification.rs
```

Gateway should not directly access database tables.

Application handlers shall consume the authoritative persistence contracts established in `adapters/database/`.

Gateway shall not create an alternative database transaction mechanism.

### PART LIII — Runtime integration

### 85\. Execution bindings

```text
src/runtime_binding/
├── mod.rs
├── execution_context_binding.rs
├── workload_admission_binding.rs
├── scheduling_binding.rs
├── cancellation_binding.rs
├── deadline_binding.rs
├── resource_budget_binding.rs
├── distributed_execution_binding.rs
├── recovery_binding.rs
└── runtime_gateway_verification.rs
```

Runtime owns general execution, scheduling, workload coordination and distributed processing.

Gateway owns the transport-specific boundary through which eligible workloads enter that infrastructure.

### PART LIV — Application integration

### 86\. Authoritative dispatch

```text
src/application_binding/
├── mod.rs
├── application_request.rs
├── application_context_binding.rs
├── operation_dispatch_binding.rs
├── operation_result_binding.rs
├── commitment_outcome_binding.rs
├── approval_outcome_binding.rs
├── pending_outcome_binding.rs
├── application_error_binding.rs
└── application_gateway_verification.rs
```

Application shall coordinate cross-domain operations.

Gateway must not become a second application orchestration layer.

### PART LV — Universal domain coverage

### 87\. Financial and operational services

The Gateway architecture shall support the existing and previously proposed domain architecture:

```text
domains/
├── accounting/
├── analytics/
├── assets/
├── audit/
├── automation/
├── banking/
├── budgeting/
├── catalogue/
├── compliance/
├── costing/
├── data/
├── environmental/
├── equity/
├── finance/
├── identity/
├── insurance/
├── inventory/
├── investment/
├── invoicing/
├── liabilities/
├── multimodal/
├── npo/
├── ownership/
├── partnerships/
├── payables/
├── payments/
├── payroll/
├── pensions/
├── receivables/
├── reporting/
├── risk/
├── security/
├── taxation/
├── transport/
├── treasury/
└── workflow/
```

This is the target integration inventory, not a claim that all listed directories currently exist.

New domains shall register their approved interfaces without requiring domain-specific logic inside Gateway.

### PART LVI — Health and readiness

### 88\. Gateway health infrastructure

```text
src/health/
├── mod.rs
├── health_context.rs
├── health_status.rs
├── liveness.rs
├── readiness.rs
├── configuration_health.rs
├── manifest_health.rs
├── identity_health_binding.rs
├── authority_health_binding.rs
├── downstream_health_binding.rs
├── resource_health.rs
├── health_evidence.rs
└── health_verification.rs
```

Health shall be based on actual evidence.

A Gateway may be alive while unable to safely admit protected requests.

Public health responses shall expose only appropriate operational information.

Detailed administrative health information shall require applicable authority.

### PART LVII — Observability

### 89\. Operational metrics

```text
src/observability/
├── mod.rs
├── observation_context.rs
├── metric_definition.rs
│
├── metrics/
│   ├── mod.rs
│   ├── request_count.rs
│   ├── request_latency.rs
│   ├── admission_latency.rs
│   ├── refusal_count.rs
│   ├── downstream_latency.rs
│   ├── active_connections.rs
│   ├── active_streams.rs
│   ├── resource_pressure.rs
│   └── circuit_breaker_status.rs
│
├── tracing/
│   ├── mod.rs
│   ├── request_trace.rs
│   ├── admission_trace.rs
│   ├── dispatch_trace.rs
│   ├── correlation_binding.rs
│   └── trace_redaction.rs
│
└── logging/
    ├── mod.rs
    ├── request_log.rs
    ├── refusal_log.rs
    ├── operational_log.rs
    └── log_redaction.rs
```

Gateway metrics shall distinguish transport success from business success.

An HTTP response count is not a financial transaction count.

### PART LVIII — Audit evidence

### 90\. Transport and access evidence

```text
src/audit_binding/
├── mod.rs
├── request_evidence.rs
├── admission_evidence.rs
├── authentication_evidence_reference.rs
├── security_decision_reference.rs
├── scope_evidence.rs
├── dispatch_evidence.rs
├── response_evidence.rs
├── privileged_request_evidence.rs
└── audit_evidence_verification.rs
```

Gateway provides transport evidence.

Security owns authoritative access evidence requirements.

Audit owns independent audit assessment.

Gateway shall not establish a competing audit ledger.

### PART LIX — Errors

### 91\. Gateway error semantics

```text
src/errors/
├── mod.rs
├── gateway_error.rs
├── error_code.rs
├── error_context.rs
├── error_classification.rs
├── retryability.rs
├── error_redaction.rs
│
├── categories/
│   ├── mod.rs
│   ├── invalid_request.rs
│   ├── invalid_address.rs
│   ├── authentication_required.rs
│   ├── authentication_invalid.rs
│   ├── authority_unavailable.rs
│   ├── scope_required.rs
│   ├── scope_conflict.rs
│   ├── access_denied.rs
│   ├── approval_required.rs
│   ├── challenge_required.rs
│   ├── service_unavailable.rs
│   ├── unsupported_operation.rs
│   ├── resource_exhausted.rs
│   ├── request_timeout.rs
│   └── uncertain_outcome.rs
│
└── mapping/
    ├── mod.rs
    ├── http_mapping.rs
    ├── websocket_mapping.rs
    ├── local_mapping.rs
    ├── application_mapping.rs
    └── legacy_error_mapping.rs
```

### 92\. HTTP error mapping

| HTTP status | Applicable meaning                                  |
| ----------- | --------------------------------------------------- |
| 400         | Invalid request structure                           |
| 401         | Authentication required or invalid                  |
| 403         | Authoritative refusal                               |
| 404         | Unknown or appropriately concealed resource         |
| 405         | Unsupported method                                  |
| 409         | Conflicting request or state                        |
| 413         | Request exceeds applicable transport budget         |
| 415         | Unsupported content type                            |
| 422         | Structurally valid but semantically invalid request |
| 429         | Admission budget exceeded                           |
| 500         | Unexpected internal failure                         |
| 502         | Invalid or failed upstream response                 |
| 503         | Required service or authority unavailable           |
| 504         | Upstream deadline exceeded                          |

Approval, challenge and uncertain-commitment outcomes require explicit machine-readable semantics rather than relying solely on HTTP status codes.

The existing `detail` and `error` response fields shall be preserved through controlled compatibility where required.

### PART LX — Compatibility

### 93\. Existing consumer preservation

```text
src/compatibility/
├── mod.rs
├── gateway_facade.rs
├── gateway_check_facade.rs
├── addresses_facade.rs
├── mount_facade.rs
├── legacy_manifest_binding.rs
├── legacy_header_binding.rs
├── legacy_book_context_binding.rs
├── legacy_error_binding.rs
├── legacy_route_aliases.rs
├── deprecation_registry.rs
└── compatibility_verification.rs
```

Compatibility shall not require preserving insecure authentication bypasses or ambiguous routing behaviour.

Such changes must be documented and migrated deliberately.

### PART LXI — Go Gateway conformance

### 94\. Shared implementation verification

```text
src/conformance/
├── mod.rs
├── gateway_contract_verification.rs
├── manifest_conformance.rs
├── routing_conformance.rs
├── authentication_conformance.rs
├── scope_conformance.rs
├── header_conformance.rs
├── error_conformance.rs
├── profile_conformance.rs
└── cross_gateway_verification.rs
```

Canonical Gateway contract and test vectors

Rust GatewayEmbedded enforcement

Go GatewayExternal enforcement

Compare routing, authentication, scope, refusal and transport outcomes

The same request under equivalent authoritative context must receive equivalent security and admission outcomes.

Implementation details may differ.

### PART LXII — Machine-readable contracts

### 95\. Contract hierarchy

```text
gateway/contracts/
├── README.md
├── gateway-contract.schema.json
├── requirements-registry.json
├── ownership-registry.json
├── compatibility-registry.json
│
├── manifests/
│   ├── service-manifest.schema.json
│   ├── service-descriptor.schema.json
│   └── endpoint-descriptor.schema.json
│
├── requests/
│   ├── request-context.schema.json
│   └── request-metadata.schema.json
│
├── responses/
│   ├── response-envelope.schema.json
│   └── operation-outcome.schema.json
│
├── addressing/
├── routing/
├── authentication/
├── authority/
├── scoping/
├── admission/
├── capabilities/
├── profiles/
├── resources/
├── errors/
└── conformance/
```

Published contracts must be reconciled with the repository's authoritative root contract registry.

A crate-local contract must not duplicate an existing normative cross-component contract.

### PART LXIII — Technical specifications

### 96\. Normative Gateway specifications

```text
gateway/specifications/
├── GATEWAY-SEMANTIC-CONTRACT.md
├── GATEWAY-SERVICE-MANIFEST.md
├── GATEWAY-ADDRESSING.md
├── GATEWAY-ROUTING.md
├── GATEWAY-REQUEST-ADMISSION.md
├── GATEWAY-PUBLIC-ENDPOINTS.md
├── GATEWAY-AUTHENTICATION.md
├── GATEWAY-TRUSTED-CONTEXT.md
├── GATEWAY-HEADER-SECURITY.md
├── GATEWAY-BOOK-SCOPING.md
├── GATEWAY-TENANT-ISOLATION.md
├── GATEWAY-SECURITY-BINDING.md
├── GATEWAY-DEPLOYMENT-PROFILES.md
├── GATEWAY-CAPABILITIES.md
├── GATEWAY-HTTP.md
├── GATEWAY-WEBSOCKET.md
├── GATEWAY-STREAMING.md
├── GATEWAY-LOCAL-TRANSPORT.md
├── GATEWAY-IDEMPOTENCY.md
├── GATEWAY-RETRY.md
├── GATEWAY-DEADLINES.md
├── GATEWAY-RESOURCE-PROTECTION.md
├── GATEWAY-CONCURRENCY.md
├── GATEWAY-RELIABILITY.md
├── GATEWAY-OFFLINE-OPERATION.md
├── GATEWAY-DISTRIBUTED-OPERATION.md
├── GATEWAY-FEDERATION.md
├── GATEWAY-ERROR-SEMANTICS.md
└── GATEWAY-CROSS-IMPLEMENTATION-CONFORMANCE.md
```

Each specification shall establish normative behaviour, invariants, failure semantics and acceptance requirements.

### PART LXIV — Engineering invariants

### 97\. Mandatory Gateway guarantees

| ID     | Guarantee                                     |
| ------ | --------------------------------------------- |
| GW-001 | Safe Rust implementation                      |
| GW-002 | One authoritative service manifest            |
| GW-003 | Validated manifest activation                 |
| GW-004 | Unambiguous address resolution                |
| GW-005 | Whole-segment route matching                  |
| GW-006 | Method-aware endpoint admission               |
| GW-007 | Explicit public endpoints                     |
| GW-008 | Reserved-header sanitisation                  |
| GW-009 | No client-asserted identity authority         |
| GW-010 | Authoritative authentication evidence         |
| GW-011 | No fallback identity                          |
| GW-012 | Authoritative organisation scope              |
| GW-013 | Authoritative Book scope                      |
| GW-014 | Scope consistency                             |
| GW-015 | Tenant isolation                              |
| GW-016 | Book isolation                                |
| GW-017 | Authoritative security decisions              |
| GW-018 | No approval bypass                            |
| GW-019 | No step-up bypass                             |
| GW-020 | Safe indeterminate decisions                  |
| GW-021 | Deployment-profile enforcement                |
| GW-022 | Capability enforcement                        |
| GW-023 | Applicable entitlement enforcement            |
| GW-024 | Exact monetary transport                      |
| GW-025 | Canonical Wire compatibility                  |
| GW-026 | Accurate commitment outcomes                  |
| GW-027 | No duplicate financial execution              |
| GW-028 | Explicit uncertain outcomes                   |
| GW-029 | Safe retry eligibility                        |
| GW-030 | Deadline propagation                          |
| GW-031 | Cancellation propagation                      |
| GW-032 | Configurable resource budgets                 |
| GW-033 | Bounded memory consumption                    |
| GW-034 | Streaming support                             |
| GW-035 | Concurrent request isolation                  |
| GW-036 | Protected transport                           |
| GW-037 | Credential confidentiality                    |
| GW-038 | Privacy-preserving diagnostics                |
| GW-039 | Authority freshness                           |
| GW-040 | Revocation-aware connections                  |
| GW-041 | Offline-first compatibility                   |
| GW-042 | Self-hosting compatibility                    |
| GW-043 | Federation compatibility                      |
| GW-044 | Failure isolation                             |
| GW-045 | Evidence-based health                         |
| GW-046 | Cross-Gateway conformance                     |
| GW-047 | No duplicate Ledger Core                      |
| GW-048 | No duplicate Security engine                  |
| GW-049 | No duplicate application engine               |
| GW-050 | No duplicate membership authority             |
| GW-051 | No duplicate Wire implementation              |
| GW-052 | No unauthorised money movement                |
| GW-053 | Backward compatibility where safe             |
| GW-054 | Complete requirement-to-evidence traceability |

### PART LXV — Testing

### 98\. Comprehensive test hierarchy

```text
gateway/tests/
├── support/
├── contracts/
├── foundation/
├── lifecycle/
├── configuration/
├── manifest/
├── registry/
├── addressing/
├── routing/
├── profiles/
├── requests/
├── admission/
├── authentication/
├── public_access/
├── context/
├── header_security/
├── scoping/
├── security/
├── access_control/
├── capabilities/
├── entitlements/
├── wire/
├── versioning/
├── discovery/
├── responses/
├── idempotency/
├── retry/
├── deadlines/
├── cancellation/
├── rate_limiting/
├── resources/
├── reliability/
├── concurrency/
├── distributed/
├── federation/
├── offline/
├── transport_security/
├── privacy/
├── documents/
├── books/
├── multimodal/
├── ledger/
├── reporting/
├── events/
├── webhooks/
├── integrations/
├── graphql/
├── database/
├── runtime/
├── application/
├── health/
├── observability/
├── audit/
├── errors/
├── compatibility/
│
├── transports/
│   ├── http/
│   ├── websocket/
│   ├── streaming/
│   ├── local/
│   └── ipc/
│
├── frameworks/
│   ├── axum/
│   └── tower/
│
├── cross_gateway/
├── property_based/
├── model_based/
├── fault_injection/
├── security_adversarial/
├── end_to_end/
└── scale/
```

### 99\. Mandatory acceptance scenarios

| Scenario                               | Required outcome                                 |
| -------------------------------------- | ------------------------------------------------ |
| Unauthenticated protected request      | Refused                                          |
| Expired token                          | Refused                                          |
| Revoked authentication authority       | Refused according to authoritative policy        |
| Forged user header                     | Removed and never trusted                        |
| Forged Book role                       | Removed and never trusted                        |
| Public route with forged identity      | Anonymous or independently verified context only |
| Unknown route resembling public prefix | Not granted public access                        |
| Missing Book scope                     | Refused when required                            |
| Conflicting Book identifiers           | Refused                                          |
| Inactive membership                    | Refused                                          |
| Membership authority unavailable       | No fabricated permission                         |
| Viewer requests restricted mutation    | Authoritative refusal                            |
| Required approval incomplete           | No execution                                     |
| Required MFA incomplete                | No execution                                     |
| Invalid service manifest               | Activation refused                               |
| Duplicate route declaration            | Validation failure                               |
| Ambiguous address                      | Refused                                          |
| Invalid URI rewrite                    | Refused                                          |
| Disabled profile service               | Not dispatched                                   |
| Unsupported contract revision          | Explicit error                                   |
| Financial decimal transmitted          | Exact value preserved                            |
| Duplicate financial request            | No duplicate commitment                          |
| Connection lost during commitment      | Uncertain outcome preserved                      |
| Large encrypted Book upload            | Bounded memory use                               |
| WebSocket authority revoked            | Appropriate connection restriction               |
| One tenant overloads Gateway           | Other tenants protected within deployment limits |
| External service unavailable           | Unrelated local operations remain available      |
| Rust and Go receive equivalent request | Equivalent authoritative admission outcome       |

### PART LXVI — Security verification

### 100\. Adversarial test organisation

```text
gateway/tests/security_adversarial/
├── forged_identity_headers.rs
├── forged_role_headers.rs
├── forged_book_context.rs
├── public_prefix_confusion.rs
├── duplicate_authority_headers.rs
├── invalid_token_context.rs
├── stale_membership.rs
├── revoked_authority.rs
├── cross_tenant_request.rs
├── cross_book_request.rs
├── conflicting_scope.rs
├── ambiguous_uri.rs
├── invalid_percent_encoding.rs
├── request_framing.rs
├── untrusted_proxy_headers.rs
├── unauthorised_websocket.rs
├── stream_authority_revocation.rs
├── excessive_request_size.rs
├── resource_exhaustion.rs
├── credential_disclosure.rs
└── internal_route_access.rs
```

Security verification must cover both the external Gateway and the embedded Rust request boundary.

Direct engine access must not bypass authoritative application security enforcement.

### PART LXVII — Fault injection

### 101\. Resilience testing

```text
gateway/tests/fault_injection/
├── identity_unavailable.rs
├── tenancy_unavailable.rs
├── security_unavailable.rs
├── database_unavailable.rs
├── downstream_timeout.rs
├── interrupted_dispatch.rs
├── uncertain_commitment.rs
├── duplicate_retry.rs
├── connection_exhaustion.rs
├── stream_interruption.rs
├── invalid_configuration_reload.rs
├── circuit_breaker_recovery.rs
├── partial_service_failure.rs
├── gateway_restart.rs
├── graceful_shutdown.rs
└── distributed_failover.rs
```

A failure must not weaken authentication, authorisation or financial correctness.

### PART LXVIII — Benchmarks

### 102\. Performance verification

```text
gateway/benches/
├── address_matching.rs
├── manifest_loading.rs
├── route_resolution.rs
├── header_sanitisation.rs
├── authentication_binding.rs
├── scope_resolution.rs
├── admission_pipeline.rs
├── local_dispatch.rs
├── concurrent_requests.rs
├── concurrent_books.rs
├── concurrent_organisations.rs
├── websocket_connections.rs
├── streaming_upload.rs
├── streaming_download.rs
├── encrypted_book_transfer.rs
├── rate_limiting.rs
├── overload_protection.rs
├── configuration_reload.rs
├── low_memory_operation.rs
└── cross_gateway_conformance.rs
```

Performance measurements shall include latency, throughput, tail latency, memory consumption, connection pressure, tenant fairness and recovery behaviour.

Performance targets shall be established using actual hardware and deployment evidence rather than fabricated throughput claims.

### PART LXIX — Fixtures

### 103\. Verification datasets

```text
gateway/fixtures/
├── manifests/
│   ├── valid/
│   ├── invalid/
│   ├── legacy/
│   └── ambiguous/
├── profiles/
├── routes/
├── requests/
├── responses/
├── headers/
├── authentication_evidence/
├── authority_evidence/
├── book_scopes/
├── organisation_scopes/
├── document_transfers/
├── encrypted_book_transfers/
├── financial_operations/
├── websocket_sessions/
├── streaming_sessions/
├── resource_scenarios/
├── failure_scenarios/
└── cross_gateway_vectors/
```

Fixtures shall use synthetic credentials and synthetic financial information.

Production secrets must never be embedded in test fixtures.

### PART LXX — Examples

### 104\. Executable examples

```text
gateway/examples/
├── embedded_gateway.rs
├── local_runtime_gateway.rs
├── sync_server_gateway.rs
├── validated_manifest.rs
├── deployment_profile.rs
├── protected_endpoint.rs
├── public_endpoint.rs
├── scoped_book_request.rs
├── trusted_request_context.rs
├── financial_operation.rs
├── idempotent_request.rs
├── document_streaming.rs
├── encrypted_book_transfer.rs
├── websocket_admission.rs
├── offline_request.rs
├── resource_admission.rs
└── graceful_shutdown.rs
```

Examples shall demonstrate the approved architecture without introducing shortcuts around security.

### PART LXXI — Engineering documentation

### 105\. Master documents

```text
gateway/
├── AGENTS.md
├── README.md
├── CHANGELOG.md
├── GATEWAY-DESIGN.md
└── GATEWAY-CONTRACT.md
```

`GATEWAY-DESIGN.md` shall describe the comprehensive architecture.

`GATEWAY-CONTRACT.md` shall establish normative behaviour, ownership and invariants.

### 106\. Supporting design documents

```text
gateway/docs/
├── RESPONSIBILITY_BOUNDARIES.md
├── DEPENDENCY_CONTRACT.md
├── DATA_MODEL.md
├── INVARIANTS.md
├── STATE_MACHINES.md
├── GATEWAY_LIFECYCLE.md
├── CONFIGURATION.md
├── SERVICE_MANIFEST.md
├── SERVICE_REGISTRY.md
├── ADDRESSING.md
├── ROUTING.md
├── DEPLOYMENT_PROFILES.md
├── REQUEST_PROCESSING.md
├── REQUEST_ADMISSION.md
├── AUTHENTICATION.md
├── PUBLIC_ENDPOINTS.md
├── TRUSTED_CONTEXT.md
├── HEADER_SECURITY.md
├── BOOK_SCOPING.md
├── TENANT_ISOLATION.md
├── CAPABILITIES.md
├── ENTITLEMENTS.md
├── TRANSPORT_ARCHITECTURE.md
├── HTTP_DESIGN.md
├── WEBSOCKET_DESIGN.md
├── STREAMING_DESIGN.md
├── LOCAL_TRANSPORT.md
├── IPC_DESIGN.md
├── API_VERSIONING.md
├── API_DISCOVERY.md
├── RESPONSE_SEMANTICS.md
├── IDEMPOTENCY.md
├── RETRY.md
├── DEADLINES.md
├── CANCELLATION.md
├── RATE_LIMITING.md
├── RESOURCE_MANAGEMENT.md
├── CONCURRENCY.md
├── RELIABILITY.md
├── FAILURE_ISOLATION.md
├── DISTRIBUTED_GATEWAY.md
├── FEDERATION.md
├── OFFLINE_OPERATION.md
├── TRANSPORT_SECURITY.md
├── PRIVACY.md
├── HEALTH_AND_READINESS.md
├── OBSERVABILITY.md
├── AUDIT_EVIDENCE.md
├── ERROR_SEMANTICS.md
├── COMPATIBILITY.md
├── GO_GATEWAY_RECONCILIATION.md
├── CROSS_GATEWAY_CONFORMANCE.md
├── SCALABILITY.md
├── MIGRATION.md
├── VERIFICATION.md
├── IMPLEMENTATION_PLAN.md
└── READINESS.md
```

### PART LXXII — Integration documentation

### 107\. Cross-component design contracts

```text
gateway/docs/integration/
├── COMMON_INTEGRATION.md
├── WIRE_INTEGRATION.md
├── DATABASE_INTEGRATION.md
├── APPLICATION_INTEGRATION.md
├── RUNTIME_INTEGRATION.md
├── SECURITY_INTEGRATION.md
├── ACCESS_CONTROL_INTEGRATION.md
├── PLATFORM_IDENTITY_INTEGRATION.md
├── DOMAIN_IDENTITY_INTEGRATION.md
├── TENANCY_INTEGRATION.md
├── BOOKS_INTEGRATION.md
├── DOCUMENTS_INTEGRATION.md
├── MULTIMODAL_INTEGRATION.md
├── LEDGER_CORE_INTEGRATION.md
├── LEDGER_SERVICES_INTEGRATION.md
├── ACCOUNTING_INTEGRATION.md
├── REPORTING_INTEGRATION.md
├── INVENTORY_INTEGRATION.md
├── CATALOGUE_INTEGRATION.md
├── TRANSPORT_INTEGRATION.md
├── OFFLINE_SYNC_INTEGRATION.md
├── EVENTS_INTEGRATION.md
├── WEBHOOKS_INTEGRATION.md
├── INTEGRATIONS_CONTRACT.md
├── GRAPHQL_INTEGRATION.md
├── CACHE_INTEGRATION.md
├── ADMIN_INTEGRATION.md
├── MONETIZATION_INTEGRATION.md
├── AUDIT_INTEGRATION.md
├── COMPLIANCE_INTEGRATION.md
├── API_SERVER_INTEGRATION.md
├── LOCAL_RUNTIME_INTEGRATION.md
├── SYNC_SERVER_INTEGRATION.md
├── WORKER_INTEGRATION.md
├── GO_GATEWAY_INTEGRATION.md
└── DOMAIN_INTERFACE_CONTRACTS.md
```

Each document shall reference authoritative contracts rather than reproduce another component's design.

### PART LXXIII — Architecture documentation

### 108\. Detailed architectural models

```text
gateway/docs/architecture/
├── overview.md
├── dependency-architecture.md
├── responsibility-boundaries.md
├── deployment-topologies.md
├── gateway-lifecycle-model.md
├── manifest-model.md
├── addressing-model.md
├── routing-model.md
├── profile-model.md
├── request-model.md
├── admission-model.md
├── authentication-model.md
├── trusted-context-model.md
├── scope-model.md
├── security-model.md
├── capability-model.md
├── entitlement-model.md
├── transport-model.md
├── http-model.md
├── websocket-model.md
├── streaming-model.md
├── local-transport-model.md
├── response-model.md
├── idempotency-model.md
├── concurrency-model.md
├── resource-model.md
├── reliability-model.md
├── distributed-model.md
├── federation-model.md
├── offline-model.md
├── document-transport-model.md
├── encrypted-book-transfer-model.md
├── financial-request-model.md
├── observability-model.md
└── verification-model.md
```

### PART LXXIV — Subsystem documentation

### 109\. Independent subsystem designs

```text
gateway/docs/subsystems/
├── foundation/
├── contracts/
├── lifecycle/
├── configuration/
├── manifest/
├── registry/
├── addressing/
├── routing/
├── profiles/
├── requests/
├── admission/
├── authentication/
├── public_access/
├── context/
├── header_security/
├── scoping/
├── security_binding/
├── access_control_binding/
├── capabilities/
├── entitlement_binding/
├── transports/
│   ├── http/
│   ├── websocket/
│   ├── streaming/
│   ├── local/
│   ├── ipc/
│   └── remote_binding/
├── frameworks/
│   ├── axum/
│   └── tower/
├── wire_binding/
├── versioning/
├── discovery/
├── api_documentation/
├── responses/
├── idempotency_binding/
├── retry/
├── deadlines/
├── cancellation/
├── rate_limiting/
├── resources/
├── reliability/
├── concurrency/
├── distributed/
├── federation_binding/
├── offline_binding/
├── transport_security/
├── privacy_binding/
├── document_binding/
├── book_binding/
├── multimodal_binding/
├── ledger_binding/
├── reporting_binding/
├── event_binding/
├── webhook_binding/
├── integration_binding/
├── graphql_binding/
├── database_binding/
├── runtime_binding/
├── application_binding/
├── health/
├── observability/
├── audit_binding/
├── errors/
├── compatibility/
└── conformance/
```

Every substantive subsystem shall have its own independently traceable design contract.

### PART LXXV — Per-file documentation

### 110\. Source-to-document mapping

```text
gateway/docs/components/
├── lib.md
├── addresses.md
├── gateway.md
│
├── admission/
│   ├── mod.md
│   ├── admission_request.md
│   ├── admission_context.md
│   ├── admission_requirement.md
│   ├── admission_decision.md
│   ├── admission_pipeline.md
│   ├── admission_receipt.md
│   ├── stages/
│   │   ├── mod.md
│   │   ├── transport_admission.md
│   │   ├── address_admission.md
│   │   ├── authentication_admission.md
│   │   ├── scope_admission.md
│   │   ├── security_admission.md
│   │   ├── capability_admission.md
│   │   ├── entitlement_admission.md
│   │   ├── resource_admission.md
│   │   └── dispatch_admission.md
│   └── outcomes/
│
├── addressing/
├── authentication/
├── routing/
└── ...every remaining source component
```

The complete documentation hierarchy shall mirror the approved implementation hierarchy.

### 111\. Mandatory per-file design standard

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
ALGORITHMS
STATE_MODEL
STATE_TRANSITIONS
VALIDATION
AUTHENTICATION_REQUIREMENTS
AUTHORISATION_REQUIREMENTS
SCOPE_REQUIREMENTS
TRANSPORT_REQUIREMENTS
SECURITY
PRIVACY
ATOMICITY
CONSISTENCY
ISOLATION
DURABILITY
DETERMINISM
CONCURRENCY
IDEMPOTENCY
TRACEABILITY
OFFLINE_BEHAVIOUR
DISTRIBUTED_BEHAVIOUR
RESOURCE_REQUIREMENTS
SCALABILITY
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

Inapplicable requirements must include a justification rather than meaningless placeholder content.

### PART LXXVI — Operations documentation

### 112\. Deployment and administration manuals

```text
gateway/docs/operations/
├── embedded-deployment.md
├── local-runtime-deployment.md
├── sync-server-deployment.md
├── external-gateway-deployment.md
├── self-hosting.md
├── distributed-deployment.md
├── configuration.md
├── service-manifest-management.md
├── deployment-profile-management.md
├── credential-management.md
├── transport-security.md
├── rate-limit-management.md
├── resource-management.md
├── connection-management.md
├── streaming-operations.md
├── performance-diagnostics.md
├── gateway-upgrade.md
├── gateway-migration.md
├── graceful-shutdown.md
├── failure-recovery.md
├── incident-response-binding.md
└── troubleshooting.md
```

### PART LXXVII — Verification documentation

### 113\. Verification and evidence

```text
gateway/docs/verification/
├── test-strategy.md
├── acceptance-matrix.md
├── manifest-verification.md
├── routing-verification.md
├── authentication-verification.md
├── scope-verification.md
├── security-verification.md
├── transport-verification.md
├── financial-request-verification.md
├── concurrency-verification.md
├── idempotency-verification.md
├── streaming-verification.md
├── offline-verification.md
├── distributed-verification.md
├── resilience-verification.md
├── cross-gateway-conformance.md
└── scalability-verification.md

gateway/docs/evidence/
├── repository-baseline.md
├── architectural-decisions.md
├── dependency-evidence.md
├── consumer-inventory.md
├── contract-reconciliation.md
├── security-evidence/
├── test-evidence/
├── benchmark-evidence/
├── migration-evidence/
├── conformance-evidence/
└── readiness-evidence/
```

The traceability chain shall remain:

```text
Institutional requirement
    → Architecture
    → Normative contract
    → Subsystem design
    → Per-file design
    → Implementation
    → Verification
    → Repository evidence
    → Readiness assessment
```

### PART LXXVIII — Administrative interface

### 114\. Illustrative Gateway administration workspace

### Gateway infrastructure

Illustrative enterprise deployment

Operational

Requests per second

### 2,480

Median admission latency

### 3.8 ms

Active connections

### 1,284

Service availability

### 98 / 100

Request activity

60 minutes ago

Now

Service manifest

Validated

Authentication authority

Available

Book authority

Available

Transport security

Verified

Downstream services

2 unavailable

Services

Security

Connections

Resources

Diagnostics

Configuration

All operational figures are fictional design examples, not measured Vimbai performance.

The actual administrative interface shall belong to Admin and the presentation layer.

Gateway supplies authoritative operational evidence.

Ordinary users should not be required to understand Gateway infrastructure to use their Books.

### PART LXXIX — Consolidated source hierarchy

### 115\. Complete proposed Gateway crate

```text
rust/crates/adapters/gateway/
├── AGENTS.md
├── Cargo.toml
├── README.md
├── CHANGELOG.md
├── GATEWAY-DESIGN.md
├── GATEWAY-CONTRACT.md
│
├── contracts/
├── specifications/
├── configuration/
├── docs/
│
├── src/
│   ├── lib.rs
│   ├── addresses.rs
│   ├── gateway.rs
│   │
│   ├── foundation/
│   ├── contracts/
│   ├── lifecycle/
│   ├── configuration/
│   ├── manifest/
│   ├── registry/
│   ├── addressing/
│   ├── routing/
│   ├── profiles/
│   ├── requests/
│   ├── admission/
│   ├── authentication/
│   ├── public_access/
│   ├── context/
│   ├── header_security/
│   ├── scoping/
│   ├── security_binding/
│   ├── access_control_binding/
│   ├── capabilities/
│   ├── entitlement_binding/
│   │
│   ├── transports/
│   │   ├── http/
│   │   ├── websocket/
│   │   ├── streaming/
│   │   ├── local/
│   │   ├── ipc/
│   │   └── remote_binding/
│   │
│   ├── frameworks/
│   │   ├── axum/
│   │   └── tower/
│   │
│   ├── wire_binding/
│   ├── versioning/
│   ├── discovery/
│   ├── api_documentation/
│   ├── responses/
│   ├── idempotency_binding/
│   ├── retry/
│   ├── deadlines/
│   ├── cancellation/
│   ├── rate_limiting/
│   ├── resources/
│   ├── reliability/
│   ├── concurrency/
│   ├── distributed/
│   ├── federation_binding/
│   ├── offline_binding/
│   ├── transport_security/
│   ├── privacy_binding/
│   ├── document_binding/
│   ├── book_binding/
│   ├── multimodal_binding/
│   ├── ledger_binding/
│   ├── reporting_binding/
│   ├── event_binding/
│   ├── webhook_binding/
│   ├── integration_binding/
│   ├── graphql_binding/
│   ├── database_binding/
│   ├── runtime_binding/
│   ├── application_binding/
│   ├── health/
│   ├── observability/
│   ├── audit_binding/
│   ├── errors/
│   ├── compatibility/
│   └── conformance/
│
├── fixtures/
├── tests/
├── benches/
├── examples/
└── tools/
```

This hierarchy represents proposed logical responsibilities.

It shall not be mechanically implemented as hundreds of empty files. Closely related responsibilities should be consolidated where doing so improves maintainability.

Domain-specific binding directories should only exist where a genuine Gateway-specific implementation is necessary. Otherwise, the generic operation registration contract is sufficient.

### PART LXXX — Dependency architecture

### 116\. Dependency restrictions

| Dependency category | Requirement                                                 |
| ------------------- | ----------------------------------------------------------- |
| Common              | Reuse authoritative shared primitives                       |
| Wire                | Reuse canonical message contracts                           |
| Platform Identity   | Reuse authentication interfaces                             |
| Security            | Consume authoritative decisions through approved interfaces |
| Tenancy             | Consume authoritative scope evidence                        |
| Application         | Dispatch through approved operation contracts               |
| Runtime             | Consume execution and resource bindings                     |
| Database            | Prefer indirect access through application contracts        |
| Ledger Core         | No independent financial algorithms                         |
| Domain crates       | Avoid direct dependency on each individual domain           |
| Axum and Tower      | Preserve existing framework integration                     |

A proposed binding does not automatically require a direct Cargo dependency.

Where direct dependencies would introduce cycles, the binding shall use an approved interface supplied by the composition root.

### PART LXXXI — Safe Rust

### 117\. Implementation requirements

The existing declaration shall remain:

```rust
#![forbid(unsafe_code)]
```

Gateway shall additionally require:

* Checked identifier and URI handling.

* Explicit error propagation.

* Safe concurrent state management.

* Controlled allocation.

* Validated configuration.

* Protected credential references.

* No unchecked assumptions about downstream authority.

* No production placeholder responses.

No failing code shall be pushed merely to demonstrate implementation progress.

### PART LXXXII — Implementation roadmap

### 118\. Dependency-first implementation sequence

| Phase | Required work                                        |
| ----- | ---------------------------------------------------- |
| 1     | Complete repository discovery and consumer inventory |
| 2     | Reconcile applicable AGENTS and ADRs                 |
| 3     | Audit complete Go Gateway implementation             |
| 4     | Reconcile shared service manifest                    |
| 5     | Freeze canonical Gateway responsibility boundaries   |
| 6     | Establish shared Gateway contracts                   |
| 7     | Preserve existing address tests                      |
| 8     | Strengthen manifest validation                       |
| 9     | Correct public-route classification                  |
| 10    | Establish complete reserved-header sanitisation      |
| 11    | Strengthen authentication bindings                   |
| 12    | Establish typed trusted request context              |
| 13    | Reconcile Tenancy authority                          |
| 14    | Strengthen Book and organisation scoping             |
| 15    | Integrate authoritative Security contracts           |
| 16    | Reconcile RBAC and ABAC bindings                     |
| 17    | Strengthen deployment-profile enforcement            |
| 18    | Establish capability and entitlement bindings        |
| 19    | Establish canonical request-admission pipeline       |
| 20    | Strengthen HTTP and framework integration            |
| 21    | Establish Wire compatibility                         |
| 22    | Establish accurate financial operation outcomes      |
| 23    | Strengthen idempotency and retry semantics           |
| 24    | Establish deadline and cancellation propagation      |
| 25    | Reconcile rate limiting and resource protection      |
| 26    | Establish reliability and failure isolation          |
| 27    | Strengthen WebSocket and streaming enforcement       |
| 28    | Integrate Documents and encrypted Books              |
| 29    | Integrate Multimodal and OCR+                        |
| 30    | Strengthen offline operation                         |
| 31    | Reconcile distributed and federated bindings         |
| 32    | Establish privacy and operational evidence           |
| 33    | Complete Rust and Go conformance verification        |
| 34    | Complete security adversarial verification           |
| 35    | Complete fault-injection verification                |
| 36    | Complete end-to-end financial verification           |
| 37    | Complete performance verification                    |
| 38    | Complete consumer migration                          |
| 39    | Complete per-file engineering documentation          |
| 40    | Complete D4 readiness assessment                     |

### PART LXXXIII — D4 readiness

### 119\. Design verification gates

### D4 design-review checklist

0/21

Complete repository and consumer discovery

Applicable AGENTS and ADRs reconciled

Existing Rust Gateway fully audited

Existing Go Gateway fully audited

Shared manifest contract frozen

Responsibility boundaries frozen

Public endpoint contracts completed

Authentication contracts reconciled

Trusted context contracts completed

Book and organisation scope contracts completed

Security interfaces verified

Routing and profile contracts frozen

Transport and Wire contracts reconciled

Financial outcome semantics specified

Concurrency and resource contracts completed

Offline and distributed contracts completed

Cross-Gateway conformance specified

Per-file design documents completed

Machine-readable contracts validated

Acceptance criteria mapped to requirements

Architectural conflicts resolved

Manual review checklist. Checking a requirement does not independently establish readiness.

D4 shall require complete, reconciled and independently traceable design contracts.

Production readiness additionally requires successful implementation, compilation, integration, security testing and operational verification.

### PART LXXXIV — Repository assessment

### 120\. Verified work and outstanding requirements

| Requirement                                   | Status                     |
| --------------------------------------------- | -------------------------- |
| Repository accessed                           | Verified                   |
| Inspection commit identified                  | Verified                   |
| Rust Gateway directory inventory              | Complete                   |
| Rust Gateway Cargo manifest                   | Fully read                 |
| src/lib.rs                                    | Fully read                 |
| src/gateway.rs                                | Fully read                 |
| src/addresses.rs                              | Fully read                 |
| Existing inline tests                         | Inspected                  |
| Go Gateway directory inventory                | Complete                   |
| Go Gateway DESIGN.md                          | Fully read                 |
| Go authentication middleware                  | Fully read                 |
| Go Book-context middleware                    | Fully read                 |
| Root AGENTS.md                                | Partially inspected        |
| Complete Go Gateway source audit              | Outstanding                |
| Complete service manifest audit               | Outstanding                |
| Complete consumer and dependency audit        | Outstanding                |
| Open PR, branch and work-claim reconciliation | Outstanding                |
| Complete ADR and roadmap reconciliation       | Outstanding                |
| Unpublished Security interfaces               | Not independently verified |
| Expanded architecture                         | Proposed                   |
| All previously discussed document families    | Included                   |
| Supporting document hierarchy                 | Specified                  |
| Individual supporting documents               | Not separately authored    |
| Compilation and test execution                | Not performed              |
| Repository modifications                      | None                       |
| D4 certification                              | Outstanding                |

The inspection was pinned to:

```text
cfb7ff9c0a3993b8323ebc9ff5daadac3769939c
```

The complete Rust Gateway source was inspected. The wider repository discovery required by `AGENTS.md` remains incomplete, so this design is a comprehensive architectural proposal rather than a frozen normative specification.

### PART LXXXV — Ultimate architectural objective

### 121\. Universal Vimbai Gateway

Individuals

Households

Communities

Companies

Governments

Institutions

HTTP · WebSocket · Streaming · Local · Federated interfaces

### VIMBAI GATEWAY

Universal trusted request boundary

Secure

Concurrent

Offline-first

Resilient

Extensible

Resource-aware

Verifiable

Distributed

Sovereign

Privacy-first

Compatible

Scalable

Authoritative Vimbai application operations

Ledger

Accounting

Inventory

Transport

Catalogue

Documents

Books

Treasury

All other domains

### 122\. Final architectural principle

The three infrastructure adapters shall have clearly separated responsibilities:

| Adapter            | Fundamental purpose                                                       |
| ------------------ | ------------------------------------------------------------------------- |
| adapters/gateway/  | Determines whether and how a request may reach an authoritative operation |
| adapters/wire/     | Determines how information is represented and exchanged                   |
| adapters/database/ | Ensures authoritative information is persisted and retrieved correctly    |

Meanwhile:

* Ledger Core establishes financial correctness.

* Security establishes authoritative security decisions.

* Application coordinates business operations.

* Runtime coordinates execution.

* Domain crates establish their respective business rules.

Vimbai Gateway shall be the trusted entrance to Vimbai, not a second implementation of Vimbai itself.

This architecture allows Vimbai to expand its Books, domains, documents, services, deployment environments and operational capabilities without requiring a fundamental Gateway redesign whenever a new component is introduced.


---

## Candidate 106: source-anchored implementation readiness

# Ownership

This file owns local gateway compatibility and secure routing rules.

# Does not own

This file does not own Book permission, journal approval or settlement.

# Invariants

Observed pinned source `rust/crates/adapters/gateway/src/addresses.rs:14` (`pub struct Mount {`): The gateway address module represents route mounts as typed declaration records.

Revision 51 source observation at 2187ba166dcc (blob dedb15e4de1ba9b59bb8dbf6695973bd52decf9f): Adapter mounts use same manifest as Go and local identity verification is separate from routing.
Proposed readiness behavior: Parity must preserve identity proof and refusal/unsupported shapes, not simulate equivalence by bypassing security.

Reconciliation rule: Keep declared service identity and route scope distinct from independently observed endpoint invocation; inventory entry cannot establish backend readiness.

# Integration

```text
authenticated scoped requests and runtime capability evidence
   ↓
local gateway compatibility and secure routing rules
   ↓
authorized application and effect owners
```

# Scalability

No semantic limit is imposed on eligible routes, scoped requests or supported versions. Enforce scoped resource budgets.

# Determinism

Freeze exact inputs, digest, configuration cut and readiness probe generation.

# Resource safety

Use bounded work; do not expose privileged telemetry or mutate active state from an unqualified check.

# Errors

Distinguish refused, failed, NotRun, unqualified and unknown outcome.

# Serialization

Record deployment role, actual artifact/config generations, target profile, cutoff and typed evidence independently. Redact secrets and protected identifiers.

# Testing

File-specific proposed acceptance (NotRun): Mock two route mount documents with distinct service IDs and one backend result absent; list both declarations and independently mark observed invocation status.

Proposed acceptance IDs GW01, GW02, GW03 in PROFILE-ACCEPTANCE.md. These cases are NotRun.


---

[Original pinned companion retained verbatim above.]
## Rev174: Gateway file-level implementation readiness

The pinned map contains 891 Rust paths. This overlay adds 888 scoped colocated contracts and preserves original source and design content. [Acceptance and compatibility](GATEWAY-ACCEPTANCE-174.md) documents the qualified boundary; new acceptance is NotRun. Existing implementations stay unchanged. No source or workflow changed.

Worked for 2m 54s

### VIMBAI SYNC SERVER

### Comprehensive system design and implementation specification

| Property                | Specification                                            |
| ----------------------- | -------------------------------------------------------- |
| Repository              | Benwellonedge28/Vimbai                                   |
| Target directory        | rust/apps/sync-server/                                   |
| Master design document  | SYNC-SERVER-DESIGN.md                                    |
| Normative contract      | SYNC-SERVER-CONTRACT.md                                  |
| Architectural layer     | Applications                                             |
| Classification          | Synchronisation service hosting and coordination         |
| Implementation language | Safe Rust                                                |
| Design readiness target | D4                                                       |
| Development strategy    | Expand the existing implementation                       |
| Deployment model        | Self-hosted, private, managed, distributed and federated |
| Repository baseline     | 66a98f8e175b74bfb85ef2516a6d3fd23e5531b1                 |

### PART I — VERIFIED REPOSITORY BASELINE

### 1\. Existing directory structure

I accessed the actual Vimbai repository through the Repository Manager and obtained the current recursive directory listing for `rust/apps/sync-server/`.

The existing application contains:

```text
rust/apps/sync-server/
├── Cargo.toml
├── src/
│   ├── main.rs
│   └── surface.rs
└── tests/
    └── sync_scenarios.rs
```

| Existing file           | Verified size |
| ----------------------- | ------------- |
| Cargo.toml              | 758 bytes     |
| src/main.rs             | 7,534 bytes   |
| src/surface.rs          | 2,383 bytes   |
| tests/sync_scenarios.rs | 21,529 bytes  |
| Total                   | 32,204 bytes  |

Sync Server already has an implementation and a substantial synchronisation scenario test file. The expanded architecture shall preserve and strengthen these existing capabilities.

The fundamental architectural principle is:

Sync Server shall host and coordinate Vimbai's synchronisation services without becoming another ledger, database engine, execution runtime, security engine or offline synchronisation engine.

### 2\. Existing package and dependencies

The complete `Cargo.toml` establishes the following package identity:

```toml
[package]
name = "vimbai_sync"
version.workspace = true
edition.workspace = true
license.workspace = true
authors.workspace = true
description = "The sync server: the Book surface a device reaches, and nothing else."

[[bin]]
name = "vimbai-sync"
path = "src/main.rs"

[dependencies]
api = { package = "vimbai_api", path = "../api-server" }
axum = { version = "0.7", features = ["ws"] }
chrono = "0.4"
serde_json = { version = "1", features = ["preserve_order"] }
sso = { package = "vimbai_sso", path = "../../crates/platform/identity" }
common = { package = "vimbai_common", path = "../../crates/common" }
vimbai_gateway = { path = "../../crates/adapters/gateway" }
tokio = { version = "1", features = ["rt-multi-thread", "macros", "net", "sync", "time"] }
```

The existing package and executable identities shall be preserved:

* Package: `vimbai_sync`

* Executable: `vimbai-sync`

An important architectural finding is that Sync Server currently depends directly on `apps/api-server/` to obtain its handlers.

This successfully avoids duplicating business handlers, but the long-term architecture should reconcile this dependency with the shared application, gateway and runtime components.

Sync Server should not need to initialise the entire general-purpose API surface merely to expose a narrow synchronisation service.

### 3\. Verified existing implementation

I have now read all four existing files, including the complete 21,529-character integration test file.

### 3.1 Existing `main.rs`

The application currently performs:

| Capability               | Existing implementation      |
| ------------------------ | ---------------------------- |
| Safe Rust                | #![forbid(unsafe_code)]      |
| CLI configuration        | Options::from_args()         |
| Listener configuration   | default_bind()               |
| Runtime construction     | Tokio multi-thread runtime   |
| HTTP hosting             | Axum                         |
| API handler reuse        | api::router()                |
| Gateway authentication   | gateway::check               |
| API governance           | api::governed()              |
| Surface restriction      | surface_only()               |
| Route classification     | surface::serves()            |
| Local data directory     | Options::store_file()        |
| JWT secret configuration | Options::secret()            |
| Listener announcement    | Actual bound address printed |
| Dynamic port assignment  | Port 0 supported             |

### 3.2 Existing configuration

| Configuration          | Current behaviour                     |
| ---------------------- | ------------------------------------- |
| --port                 | Binds to the specified loopback port  |
| --bind                 | Specifies a listener address          |
| --data-dir             | Specifies local data directory        |
| --help                 | Displays usage                        |
| VIMBAI_SYNC_ADDR       | Supplies default bind address         |
| VIMBAI_JWT_SECRET      | Supplies configured signing secret    |
| VIMBAI_STORE_FILE      | Set by Sync Server during startup     |
| Default address        | 127.0.0.1:8100                        |
| Default data directory | Temporary directory under vimbai-sync |
| Local storage filename | store.json                            |

These existing interfaces require compatibility consideration.

### 3.3 Existing synchronisation surface

The actual `surface.rs` defines:

```rust
pub const SURFACE: [&str; 3] = [
    "/identity",
    "/books",
    "/health",
];
```

The server allows paths under these three prefixes.

The current surface explicitly refuses unrelated paths such as:

```text
/
/journals
/accounts/1000/postings
/accounting/journal-entries
/book-sync/books
/booksomething
/identityx
```

This is a valuable existing architectural restriction.

The expanded application must preserve the narrow service boundary and strengthen it from prefix-based filtering to authoritative route-and-method capability selection.

### 4\. Verified existing synchronisation tests

The application contains seven process-level integration tests and four unit tests.

| Existing integration test                                                              | Behaviour specified                                         |
| -------------------------------------------------------------------------------------- | ----------------------------------------------------------- |
| a_device_that_was_away_syncs_once_and_not_twice                                        | Repeated pushes do not duplicate stored entries             |
| two_devices_that_changed_the_same_ledger_entry_are_told_rather_than_one_losing_quietly | Conflicting versions produce a conflict response            |
| a_note_may_lose_an_update_but_says_so                                                  | Last-write-wins behaviour is disclosed for notes            |
| a_batch_that_was_interrupted_resumes_rather_than_starting_again                        | Previously accepted entries are recognised during retries   |
| a_sync_server_will_not_post_a_journal_entry                                            | Accounting posting endpoint is refused                      |
| the_secret_a_deployment_supplies_is_the_one_tokens_are_signed_with                     | Configured signing secret is respected                      |
| a_server_told_only_by_the_environment_starts_and_answers                               | Environment-based listener configuration works as specified |

These are verified test definitions, not newly executed test results.

### 4.1 Existing tested push contract

```http
POST /books/{book_id}/entries/push
Authorization: Bearer <token>
X-Book-Id: <book_id>
Content-Type: application/json
```

Example payload derived from the existing tests:

```json
{
  "device_id": "device-identifier",
  "entries": [
    {
      "entry_id": "e1",
      "payload": "AAAA"
    },
    {
      "entry_id": "e2",
      "payload": "BBBB"
    }
  ]
}
```

The existing tests expect response fields including:

```json
{
  "accepted": 2,
  "already_stored": 0
}
```

### 4.2 Existing tested pull contract

```http
GET /books/{book_id}/entries?since=0&limit=1000
```

The existing tests expect fields including:

```json
{
  "count": 3,
  "book_seq": 3
}
```

The test's `limit=1000` is a request parameter. It must not be interpreted as proof of a universal maximum Book size.

### 4.3 Existing tested conflict behaviour

The tests submit record metadata in the following form:

```json
{
  "entry_id": "a1",
  "payload": "AAAA",
  "record": {
    "key": "journal_entry:42",
    "version": 0
  }
}
```

A subsequent incompatible update to the same record version is expected to return HTTP `409`.

The test also expects a refused batch to store nothing.

However, the test named for two devices actually submits both updates using the same registered device identifier. It therefore does not establish true cross-device concurrency correctness.

Furthermore, the presence of `journal_entry:42` in synchronisation metadata does not prove that the authoritative financial ledger is being posted or verified. Sync Server must preserve that distinction.

### 5\. Existing weaknesses requiring correction

| Verified finding                                               | Required improvement                                                 |
| -------------------------------------------------------------- | -------------------------------------------------------------------- |
| JWT fallback secret derived from system time                   | Replace with authoritative cryptographically secure key provisioning |
| Secret file write errors ignored                               | Fail safely when required key persistence fails                      |
| Secret path uses with_file_name("jwt_secret")                  | Correctly isolate installation-specific key references               |
| Temporary directory used by default                            | Explicit durable production storage configuration                    |
| Process-wide environment variables mutated at startup          | Prefer typed dependency configuration                                |
| Entire API router initialised                                  | Compose only approved synchronisation handlers                       |
| Surface permits entire /identity and /books prefixes           | Enforce exact registered operation and method permissions            |
| Direct Tokio runtime construction                              | Reconcile with shared crates/platform/runtime/                                |
| Startup and serving errors use panics                          | Structured startup and shutdown outcomes                             |
| No explicit graceful shutdown in this application              | Integrate shared lifecycle management                                |
| Listener announcement occurs before complete service readiness | Separate bound-listener status from readiness                        |
| No explicit TLS listener configuration in this application     | Integrate authoritative transport security                           |
| Raw data directory printed                                     | Apply appropriate operational redaction                              |
| Integration tests silently return when binary is absent        | Mandatory release verification must fail when tests cannot execute   |
| Conflict test uses one device identity                         | Add actual multi-device concurrent tests                             |
| HTTP test client uses incomplete response-length handling      | Strengthen transport test harness                                    |
| Startup test deadline surrounds blocking reads                 | Enforce an actual bounded startup deadline                           |
| Tests parse JSON through string searching                      | Use authoritative structured JSON parsing                            |
| Middleware comment and composition require reconciliation      | Verify actual request execution order                                |

Some capabilities may already exist in the reused API, gateway or platform components. Their absence from `apps/sync-server/` does not establish their absence from Vimbai as a whole.

The timestamp-derived signing secret is the most urgent directly verified security weakness. It should be corrected before exposing an unconfigured Sync Server to an untrusted network.

### 6\. Verified supporting architecture

At the same repository commit, I inspected the existing Offline Sync crate and its design document.

```text
rust/crates/platform/offline-sync/
├── Cargo.toml
├── OFFLINE-SYNC-DESIGN.md
└── src/
    ├── lib.rs
    ├── conflict.rs
    └── sync.rs
```

The existing Offline Sync implementation already owns:

* Shared Book synchronisation.

* Membership checks.

* Device registration.

* Encrypted entry storage.

* Push and pull operations.

* Record version tracking.

* Conflict detection.

* Synchronisation sequence management.

* Duplicate entry handling.

* Book metadata synchronisation.

* Wrapped-key invitations.

* Book-level audit records.

Its existing persistent record kinds include:

```text
SyncBook
SyncMembership
SyncDevice
SyncEntry
SyncMetadata
SyncAudit
SyncRecordVersion
```

None of these persistent models shall be independently recreated inside Sync Server.

I also inspected the directory for the proposed shared runtime:

```text
rust/crates/platform/runtime/
└── RUNTIME-DESIGN.md
```

At the verified commit, this directory contains a design document but no Rust implementation or Cargo manifest.

Consequently, integration with the shared runtime is a target architectural requirement, not a currently available dependency.

The existing Tokio bootstrap must remain functional until the shared runtime provides a suitable replacement.

### 7\. Existing Offline Sync concerns relevant to the server

The inspected `conflict.rs` currently permits last-write-wins for six record families:

```rust
pub const MAY_LOSE_UPDATES: [&str; 6] = [
    "note",
    "draft",
    "preference",
    "view",
    "setting",
    "template",
];
```

The family is derived from a client-supplied record key.

This creates an important trust-boundary requirement: a client must not be able to disguise a financially significant operation as a note or preference to obtain weaker conflict handling.

The correction belongs primarily in Offline Sync, the application layer and authoritative domain contracts—not in a second conflict engine inside Sync Server.

The server shall enforce the appropriate interfaces and refuse unsupported security or consistency claims.

### PART II — PURPOSE AND ARCHITECTURAL POSITION

### 8\. Purpose

Sync Server shall be Vimbai's dedicated network-facing synchronisation host.

It shall enable authorised devices and installations to exchange existing financial and operational information securely, efficiently and reliably without requiring continuous internet connectivity.

It shall support:

* Personal devices.

* Household Books.

* Community Books.

* Sole traders.

* Companies.

* Nonprofit organisations.

* Financial institutions.

* Government installations.

* International organisations.

* Independently self-hosted installations.

* Federated Vimbai environments.

These are deployment and usage possibilities, not hardcoded industry-specific server implementations.

The server shall remain independently deployable, restartable, scalable and governable without requiring the general-purpose API Server to scale at the same rate.

### 9\. Fundamental guarantees

| Guarantee        | Required meaning                                                                 |
| ---------------- | -------------------------------------------------------------------------------- |
| Authentication   | Every protected request has verified identity                                    |
| Authorisation    | Every operation is permitted for its actual scope                                |
| Confidentiality  | Protected information is not unnecessarily exposed                               |
| Integrity        | Unauthorised modifications are detectable                                        |
| Idempotency      | Repeated delivery does not duplicate accepted operations                         |
| Durability       | Acknowledged durable entries survive supported failures                          |
| Consistency      | Responses reflect authoritative synchronisation state                            |
| Recoverability   | Interrupted sessions can safely resume                                           |
| Traceability     | Synchronisation operations remain attributable                                   |
| Isolation        | Books and organisations cannot access each other's information without authority |
| Determinism      | Equivalent authoritative inputs produce equivalent outcomes                      |
| Scalability      | No arbitrary hardcoded business-volume ceilings                                  |
| Availability     | Unrelated Books remain available where infrastructure permits                    |
| Sovereignty      | Independent hosting does not require central Vimbai services                     |
| Compatibility    | Supported clients can continue synchronising across upgrades                     |
| Financial safety | Synchronisation cannot bypass financial invariants                               |

### 10\. Architectural responsibility boundaries

| Component                     | Authoritative responsibility                                  | Sync Server responsibility                               |
| ----------------------------- | ------------------------------------------------------------- | -------------------------------------------------------- |
| common/                       | Shared primitives, Money, IDs and dates                       | Consume authoritative types                              |
| runtime/                      | Execution, scheduling, concurrency, supervision and resources | Host synchronisation workloads                           |
| platform/offline-sync/        | Replication, ordering, conflict handling and checkpoints      | Expose and coordinate published sync operations          |
| platform/books/               | Book lifecycle and portable Book formats, when implemented    | Expose approved Book-related operations                  |
| platform/tenancy/             | Organisation and Book scope                                   | Enforce authoritative scope                              |
| platform/identity/            | Authentication and credentials                                | Integrate authentication                                 |
| platform/access-control/rbac/ | Role decisions                                                | Consume role decisions                                   |
| platform/access-control/abac/ | Attribute decisions                                           | Consume contextual decisions                             |
| domains/security/             | Zero-trust policy and security decisions                      | Enforce decisions at the server boundary                 |
| kernel/ledger-core/           | Financial posting and ledger invariants                       | Never duplicate or bypass                                |
| kernel/ledger-services/       | Ledger operations and views                                   | Integrate approved verification interfaces indirectly    |
| domains/accounting/           | Accounting treatment                                          | No accounting calculations                               |
| application/                  | Business and administrative orchestration                     | Invoke approved use cases                                |
| adapters/database/            | Persistence and transactions                                  | Bind authoritative storage                               |
| adapters/gateway/             | Request boundary and gateway enforcement                      | Reuse gateway rules                                      |
| adapters/wire/                | Canonical wire representations                                | Reuse published protocol contracts                       |
| platform/documents/           | Document content, revisions and lifecycle                     | Host authorised document synchronisation                 |
| domains/multimodal/           | OCR+ and multimodal processing                                | No extraction or recognition engine                      |
| platform/events/              | Event delivery                                                | Publish synchronisation lifecycle events                 |
| platform/cache/               | Cache management                                              | Request applicable cache operations                      |
| platform/integrations/        | External provider integration                                 | Consume approved provider interfaces                     |
| platform/notifications/       | Notification delivery                                         | Publish applicable events only                           |
| platform/admin/               | Administrative operations                                     | Expose approved operational controls                     |
| apps/api-server/              | General-purpose network API hosting                           | Preserve shared handlers without duplicating API hosting |
| apps/local-runtime/           | Independent local execution                                   | Communicate through supported sync interfaces            |
| apps/worker/                  | Background workload hosting                                   | Delegate supported background operations                 |
| apps/store-move/              | Storage relocation and controlled cutover                     | Coordinate synchronisation barriers                      |

### 11\. Architectural position

Mobile devices

Local runtimes

Remote installations

Gateway and transport boundary

Authentication · Request validation · Transport protection

apps/sync-server

Hosting · Surface selection · Sessions · Streaming · Lifecycle · Operational coordination

Application orchestration

Offline Sync

Security and tenancy

Shared runtime

Authoritative storage

Database adapter · Protected content storage

### 12\. Sync Server versus Offline Sync

This distinction must remain explicit.

| Capability               | Sync Server         | Offline Sync                             |
| ------------------------ | ------------------- | ---------------------------------------- |
| Open network listener    | Owns                | Does not own                             |
| Host HTTP endpoints      | Owns                | Does not own                             |
| Select exposed routes    | Owns                | Publishes operations                     |
| Connection lifecycle     | Coordinates         | Does not own                             |
| Request authentication   | Integrates          | Consumes verified context                |
| Push algorithm           | Delegates           | Owns                                     |
| Pull algorithm           | Delegates           | Owns                                     |
| Duplicate detection      | Delegates           | Owns                                     |
| Conflict resolution      | Delegates           | Owns                                     |
| Replica state            | Delegates           | Owns                                     |
| Synchronisation ordering | Delegates           | Owns                                     |
| Transport backpressure   | Coordinates         | Supplies stream semantics                |
| Durable acknowledgement  | Delivers            | Determines with storage                  |
| Operational readiness    | Owns host readiness | Supplies component readiness             |
| Financial verification   | Delegates           | Integrates authoritative financial rules |

Sync Server is the host. Offline Sync is the synchronisation service.

### 13\. Independent application deployment

The Sync Server shall support independent:

* Deployment.

* Restart.

* Scaling.

* Resource policies.

* Network exposure.

* Health monitoring.

* Maintenance.

* Upgrade.

* Failure containment.

However, independent deployment must not mean independently redefining Book membership, ledger state or financial authority.

### PART III — COMPREHENSIVE EXPANDED DIRECTORY STRUCTURE

### 14\. Root directory

The following directory structure is the proposed target architecture.

```text
rust/apps/sync-server/
├── AGENTS.md
├── Cargo.toml
├── README.md
├── CHANGELOG.md
├── SYNC-SERVER-DESIGN.md
├── SYNC-SERVER-CONTRACT.md
│
├── src/
├── contracts/
├── specifications/
├── configuration/
├── deployment/
├── policies/
├── runbooks/
├── docs/
├── fixtures/
├── tests/
├── benches/
└── examples/
```

Existing files shall be preserved and progressively reorganised.

### 15\. Complete proposed source architecture

```text
src/
├── main.rs
├── lib.rs
│
├── foundation/
├── cli/
├── configuration/
├── bootstrap/
├── lifecycle/
├── hosting/
├── listeners/
├── surface/
├── routing/
├── transport/
├── protocol_binding/
├── connections/
├── sessions/
├── negotiation/
├── admission/
├── request/
├── response/
├── synchronisation/
├── streaming/
├── subscriptions/
├── content_binding/
├── device_binding/
├── book_binding/
├── identity_binding/
├── access_control_binding/
├── security_binding/
├── tenancy_binding/
├── application_binding/
├── offline_sync_binding/
├── gateway_binding/
├── wire_binding/
├── storage_binding/
├── runtime_binding/
├── federation_binding/
├── distributed/
├── coordination/
├── resources/
├── resilience/
├── recovery/
├── maintenance/
├── health/
├── observability/
├── events_binding/
├── administration/
├── compatibility/
├── diagnostics/
└── errors/
```

These are logical responsibility boundaries. Small modules may be consolidated where separate files would create unnecessary fragmentation.

No directory shall be introduced merely to contain empty placeholders.

### 16\. Foundation

```text
foundation/
├── mod.rs
├── server_identity.rs
├── instance_context.rs
├── server_state.rs
├── hosting_mode.rs
├── connection_reference.rs
├── session_reference.rs
├── request_reference.rs
├── operation_context.rs
├── capability_reference.rs
└── version.rs
```

Foundation shall define application-specific hosting concepts.

Generic identifiers, timestamps, monetary types and cryptographic primitives shall remain in their authoritative components.

### 17\. CLI

```text
cli/
├── mod.rs
├── arguments.rs
├── parser.rs
├── validation.rs
├── dispatch.rs
├── help.rs
├── version.rs
├── exit_status.rs
│
└── commands/
    ├── mod.rs
    ├── serve.rs
    ├── check_config.rs
    ├── print_capabilities.rs
    └── diagnostics.rs
```

The existing CLI shall remain supported:

```bash
vimbai-sync --port 8100
vimbai-sync --bind 127.0.0.1:8100
vimbai-sync --data-dir /var/lib/vimbai
```

New commands shall be introduced through documented compatibility procedures.

### 18\. Configuration

```text
configuration/
├── mod.rs
├── model.rs
├── loader.rs
├── precedence.rs
├── validation.rs
├── defaults.rs
├── environment.rs
├── effective_configuration.rs
├── protected_references.rs
├── reload.rs
│
├── network/
│   ├── mod.rs
│   ├── listeners.rs
│   ├── transport.rs
│   ├── trusted_proxies.rs
│   └── timeouts.rs
│
├── storage/
│   ├── mod.rs
│   ├── backend_reference.rs
│   ├── data_directory.rs
│   └── durability_policy.rs
│
├── security/
│   ├── mod.rs
│   ├── credential_reference.rs
│   ├── identity_provider.rs
│   ├── transport_policy.rs
│   └── access_policy.rs
│
└── operation/
    ├── mod.rs
    ├── runtime_policy.rs
    ├── resource_policy.rs
    ├── maintenance_policy.rs
    └── observability_policy.rs
```

Configuration shall be typed, validated and explicit.

Security-sensitive configuration must not silently fall back to insecure defaults.

### 19\. Bootstrap

```text
bootstrap/
├── mod.rs
├── initialise.rs
├── composition.rs
├── dependencies.rs
├── configuration_binding.rs
├── security_initialisation.rs
├── storage_initialisation.rs
├── runtime_initialisation.rs
├── surface_initialisation.rs
├── listener_initialisation.rs
├── readiness_validation.rs
└── startup_report.rs
```

Bootstrap shall assemble only the dependencies required by the synchronisation host.

The server must not initialise unrelated financial service handlers unnecessarily.

### 20\. Lifecycle

```text
lifecycle/
├── mod.rs
├── startup.rs
├── readiness.rs
├── running.rs
├── degraded.rs
├── draining.rs
├── shutdown.rs
├── restart.rs
├── signal_binding.rs
├── cancellation_binding.rs
└── termination_report.rs
```

The lifecycle shall distinguish a bound socket from a fully ready service.

Graceful shutdown shall stop admitting new operations, handle in-flight requests through authoritative cancellation and durability contracts, and close resources safely.

### 21\. Hosting

```text
hosting/
├── mod.rs
├── host.rs
├── service_composition.rs
├── host_context.rs
├── host_capabilities.rs
├── standalone.rs
├── gateway_hosted.rs
├── embedded_test_host.rs
└── deployment_identity.rs
```

Hosting shall define how the synchronisation service is assembled and exposed.

It shall not implement an independent financial engine.

### 22\. Listeners

```text
listeners/
├── mod.rs
├── listener_descriptor.rs
├── binding.rs
├── bound_address.rs
├── listener_lifecycle.rs
├── listener_policy.rs
│
├── tcp/
│   ├── mod.rs
│   ├── configuration.rs
│   └── binding.rs
│
└── protected/
    ├── mod.rs
    ├── transport_security_binding.rs
    └── certificate_reference.rs
```

The existing address and dynamic port functionality shall be retained.

Network listener management belongs to the host, while cryptographic implementation and transport security policy belong to authoritative security and gateway components.

### 23\. Surface

The existing `src/surface.rs` shall evolve into:

```text
surface/
├── mod.rs
├── manifest_binding.rs
├── operation_registry.rs
├── route_capabilities.rs
├── method_capabilities.rs
├── allowed_operations.rs
├── denied_operations.rs
├── surface_validation.rs
├── refusal.rs
├── compatibility.rs
│
└── categories/
    ├── mod.rs
    ├── identity.rs
    ├── books.rs
    ├── devices.rs
    ├── synchronisation.rs
    ├── content.rs
    └── health.rs
```

The surface shall use authoritative operation identifiers and route definitions.

It must not become another manually maintained copy of Vimbai's complete service catalogue.

### 24\. Routing

```text
routing/
├── mod.rs
├── composition.rs
├── route_selection.rs
├── handler_binding.rs
├── method_validation.rs
├── path_validation.rs
├── route_version.rs
├── fallback.rs
│
└── middleware/
    ├── mod.rs
    ├── composition.rs
    ├── request_context.rs
    ├── surface_guard.rs
    ├── gateway_binding.rs
    ├── admission_binding.rs
    └── response_binding.rs
```

Only approved synchronisation routes shall be mounted.

A request should not become accessible simply because a new route was added under `/books` or `/identity` in API Server.

### 25\. Transport

```text
transport/
├── mod.rs
├── transport_capabilities.rs
├── transport_context.rs
├── transport_selection.rs
│
├── http/
│   ├── mod.rs
│   ├── hosting.rs
│   ├── request_binding.rs
│   ├── response_binding.rs
│   └── streaming_binding.rs
│
├── websocket/
│   ├── mod.rs
│   ├── upgrade_binding.rs
│   ├── session_binding.rs
│   ├── message_binding.rs
│   └── close_binding.rs
│
└── security/
    ├── mod.rs
    ├── protected_transport.rs
    ├── peer_identity_binding.rs
    └── transport_evidence.rs
```

HTTP is the verified existing transport.

WebSocket support is proposed. Although the existing Axum dependency enables its `ws` feature, the inspected application does not establish an implemented WebSocket synchronisation protocol.

Additional transports shall only be exposed when supported by authoritative protocol contracts.

### 26\. Protocol binding

```text
protocol_binding/
├── mod.rs
├── protocol_reference.rs
├── version_binding.rs
├── message_binding.rs
├── envelope_binding.rs
├── capability_binding.rs
├── error_binding.rs
├── compatibility_binding.rs
└── validation_binding.rs
```

The server shall consume the canonical synchronisation protocol.

It shall not independently redefine synchronisation messages, record encodings or financial representations.

### 27\. Connections

```text
connections/
├── mod.rs
├── connection_context.rs
├── connection_registry.rs
├── admission.rs
├── lifecycle.rs
├── activity.rs
├── idle_policy.rs
├── disconnect.rs
├── draining.rs
└── connection_evidence.rs
```

Connection management concerns active network connections.

It is distinct from authoritative device registration and durable synchronisation state.

A disconnected socket must not cause accepted financial or synchronisation information to disappear.

### 28\. Sessions

```text
sessions/
├── mod.rs
├── session_context.rs
├── session_binding.rs
├── establishment.rs
├── validation.rs
├── book_scope.rs
├── device_scope.rs
├── expiry.rs
├── revocation.rs
├── renewal_binding.rs
├── resume_binding.rs
└── termination.rs
```

Sync Server may maintain transient transport-session state.

Authoritative identity sessions, device permissions and durable replication checkpoints remain owned elsewhere.

### 29\. Capability negotiation

```text
negotiation/
├── mod.rs
├── client_capabilities.rs
├── server_capabilities.rs
├── protocol_selection.rs
├── transport_selection.rs
├── compression_binding.rs
├── feature_eligibility.rs
├── compatibility_result.rs
└── negotiation_response.rs
```

Negotiation shall determine which mutually supported synchronisation features can be used.

A client must not be able to negotiate away mandatory security, authorisation or financial integrity requirements.

### 30\. Admission

```text
admission/
├── mod.rs
├── admission_context.rs
├── admission_binding.rs
├── connection_admission.rs
├── request_admission.rs
├── tenant_admission.rs
├── device_admission.rs
├── workload_admission.rs
├── rate_policy_binding.rs
├── pressure_binding.rs
└── refusal.rs
```

Admission shall integrate gateway, security and runtime policies.

The server shall not create another generic rate-limiting or resource allocation engine.

### 31\. Request processing

```text
request/
├── mod.rs
├── context.rs
├── correlation.rs
├── operation_selection.rs
├── scope_binding.rs
├── identity_binding.rs
├── device_binding.rs
├── body_binding.rs
├── validation_binding.rs
├── cancellation_binding.rs
└── dispatch.rs
```

The request layer shall establish the verified context required by authoritative application operations.

Client-supplied user, organisation, Book and device identifiers shall be treated as claims until validated.

### 32\. Response processing

```text
response/
├── mod.rs
├── response_context.rs
├── outcome_mapping.rs
├── acknowledgement_binding.rs
├── conflict_binding.rs
├── continuation_binding.rs
├── retry_guidance.rs
├── error_mapping.rs
├── redaction.rs
└── response_publication.rs
```

The server shall faithfully communicate authoritative outcomes.

A transport success response must not be confused with financial acceptance or durable synchronisation completion.

### 33\. Synchronisation hosting

```text
synchronisation/
├── mod.rs
├── operation_dispatch.rs
├── operation_context.rs
│
├── push/
│   ├── mod.rs
│   ├── handler.rs
│   ├── request_binding.rs
│   ├── batch_binding.rs
│   ├── execution_binding.rs
│   └── acknowledgement.rs
│
├── pull/
│   ├── mod.rs
│   ├── handler.rs
│   ├── request_binding.rs
│   ├── cursor_binding.rs
│   ├── execution_binding.rs
│   └── continuation.rs
│
├── bidirectional/
│   ├── mod.rs
│   ├── session_coordination.rs
│   ├── exchange_binding.rs
│   └── completion.rs
│
├── resume/
│   ├── mod.rs
│   ├── request_binding.rs
│   ├── checkpoint_binding.rs
│   └── continuation.rs
│
└── status/
    ├── mod.rs
    ├── device_status.rs
    ├── book_status.rs
    └── synchronisation_status.rs
```

These modules shall be thin hosting interfaces over Offline Sync and application use cases.

There shall be no second implementation of push, pull, conflict detection, sequence allocation or durable checkpoint calculation.

### 34\. Streaming

```text
streaming/
├── mod.rs
├── stream_context.rs
├── stream_binding.rs
├── stream_lifecycle.rs
├── cancellation.rs
│
├── inbound/
│   ├── mod.rs
│   ├── message_stream.rs
│   ├── batch_stream.rs
│   └── content_stream.rs
│
├── outbound/
│   ├── mod.rs
│   ├── entry_stream.rs
│   ├── snapshot_stream.rs
│   └── content_stream.rs
│
└── flow_control/
    ├── mod.rs
    ├── backpressure_binding.rs
    ├── resource_binding.rs
    ├── acknowledgement_binding.rs
    └── interruption.rs
```

Streaming shall support large synchronisation workloads without loading an entire Book into memory.

The underlying runtime, wire and storage components shall provide the applicable bounded processing and stream semantics.

### 35\. Subscriptions

```text
subscriptions/
├── mod.rs
├── subscription_context.rs
├── registration_binding.rs
├── authorisation_binding.rs
├── change_notification_binding.rs
├── connection_binding.rs
├── invalidation.rs
├── revocation.rs
└── termination.rs
```

Subscriptions may notify an authorised device that new synchronisation information is available.

Notifications are not authoritative replication records.

A device that misses a notification must still be able to recover through ordinary pull operations.

### 36\. Content binding

```text
content_binding/
├── mod.rs
├── content_reference.rs
├── upload_binding.rs
├── download_binding.rs
├── chunk_binding.rs
├── continuation_binding.rs
├── integrity_binding.rs
├── encryption_binding.rs
├── authorisation_binding.rs
├── document_binding.rs
└── completion.rs
```

The server shall coordinate supported document and attachment transfers.

It shall not own a second document repository, content-addressing engine, encryption implementation or OCR system.

### 37\. Device binding

```text
device_binding/
├── mod.rs
├── registration.rs
├── device_identity.rs
├── device_context.rs
├── device_authorisation.rs
├── device_status.rs
├── device_revocation.rs
├── device_reenrolment.rs
└── checkpoint_reference.rs
```

Device registration and authoritative device state shall be delegated to the responsible platform components.

A client-supplied device identifier alone must never establish trusted device identity.

### 38\. Book binding

```text
book_binding/
├── mod.rs
├── book_context.rs
├── book_selection.rs
├── book_membership.rs
├── book_capabilities.rs
├── book_authority.rs
├── book_metadata_binding.rs
├── invitation_binding.rs
├── wrapped_key_binding.rs
├── book_status.rs
└── book_access_revocation.rs
```

The server shall expose only approved Book operations.

It must not independently implement Book creation rules, ownership changes, invitation acceptance, role inheritance or key distribution.

### 39\. Identity binding

```text
identity_binding/
├── mod.rs
├── authentication.rs
├── token_validation.rs
├── principal_context.rs
├── session_validation.rs
├── service_identity.rs
├── device_identity.rs
├── credential_reference.rs
├── step_up_binding.rs
├── revocation_binding.rs
└── identity_error.rs
```

The current `vimbai_sso` integration shall be preserved and strengthened.

JWT signing and verification algorithms shall remain in authoritative identity and security components.

### 40\. Access-control binding

```text
access_control_binding/
├── mod.rs
├── operation_permission.rs
├── role_binding.rs
├── attribute_binding.rs
├── scope_binding.rs
├── decision_binding.rs
├── obligation_binding.rs
└── refusal.rs
```

RBAC and ABAC decisions shall be obtained from authoritative access-control interfaces.

Sync Server shall not maintain an independent list of business roles and permissions.

### 41\. Security binding

```text
security_binding/
├── mod.rs
├── security_context.rs
├── zero_trust_binding.rs
├── request_authorisation.rs
├── transport_policy.rs
├── key_reference.rs
├── data_classification.rs
├── replay_protection_binding.rs
├── integrity_binding.rs
├── revocation.rs
├── quarantine.rs
├── incident_binding.rs
├── audit_evidence.rs
└── redaction.rs
```

The server shall enforce security decisions without recreating the Security domain.

### 42\. Tenancy binding

```text
tenancy_binding/
├── mod.rs
├── organisation_context.rs
├── book_context.rs
├── membership_context.rs
├── ownership_binding.rs
├── scope_validation.rs
├── isolation_binding.rs
└── authority_transition.rs
```

Organisation and Book ownership shall remain authoritative.

A path parameter, HTTP header or payload field must not override validated tenancy context.

### 43\. Application binding

```text
application_binding/
├── mod.rs
├── application_context.rs
├── operation_registry.rs
├── use_case_binding.rs
├── request_dispatch.rs
├── result_binding.rs
├── cancellation_binding.rs
└── service_readiness.rs
```

The existing API handler reuse shall progressively converge on shared application interfaces.

No business use case shall be independently implemented inside the synchronisation host.

### 44\. Offline Sync binding

```text
offline_sync_binding/
├── mod.rs
├── service_binding.rs
├── push_binding.rs
├── pull_binding.rs
├── replica_binding.rs
├── checkpoint_binding.rs
├── conflict_binding.rs
├── ordering_binding.rs
├── snapshot_binding.rs
├── reconciliation_binding.rs
├── metadata_binding.rs
└── readiness.rs
```

This directory is the explicit integration boundary with:

```text
rust/crates/platform/offline-sync/
```

It shall consume authoritative interfaces, not duplicate their implementation.

### 45\. Gateway binding

```text
gateway_binding/
├── mod.rs
├── gateway_context.rs
├── manifest_binding.rs
├── route_binding.rs
├── authentication_binding.rs
├── header_sanitisation_binding.rs
├── trusted_proxy_binding.rs
├── governance_binding.rs
└── refusal_mapping.rs
```

The existing `vimbai_gateway` integration shall be retained.

Standalone and gateway-hosted deployments must enforce equivalent trust boundaries.

### 46\. Wire binding

```text
wire_binding/
├── mod.rs
├── request_codec_binding.rs
├── response_codec_binding.rs
├── protocol_version.rs
├── message_validation.rs
├── canonical_encoding.rs
├── exact_value_binding.rs
└── compatibility.rs
```

Canonical serialisation remains owned by `adapters/wire/`.

The server shall not introduce a separate representation of Money, journal entries or financial documents.

### 47\. Storage binding

```text
storage_binding/
├── mod.rs
├── store_reference.rs
├── backend_selection_binding.rs
├── connection_binding.rs
├── capability_binding.rs
├── durability_binding.rs
├── transaction_binding.rs
├── readiness.rs
├── recovery_binding.rs
└── shutdown.rs
```

The database adapter shall remain the authoritative persistence implementation.

No SQL, Cypher, independent connection pool or custom database engine shall be introduced inside Sync Server.

### 48\. Runtime binding

```text
runtime_binding/
├── mod.rs
├── runtime_context.rs
├── bootstrap_binding.rs
├── workload_registration.rs
├── execution_binding.rs
├── concurrency_binding.rs
├── resource_policy_binding.rs
├── backpressure_binding.rs
├── cancellation_binding.rs
├── deadline_binding.rs
├── supervision_binding.rs
└── shutdown_binding.rs
```

Once `crates/platform/runtime/` becomes available, the application shall use its authoritative execution interfaces.

Until then, the existing Tokio host bootstrap shall remain functional through a narrow compatibility boundary.

Sync Server shall not implement a competing scheduler, thread pool, distributed executor or general-purpose task queue.

### 49\. Federation binding

```text
federation_binding/
├── mod.rs
├── peer_context.rs
├── installation_identity.rs
├── trust_binding.rs
├── capability_negotiation.rs
├── authority_binding.rs
├── exchange_binding.rs
├── revocation_binding.rs
├── reconciliation_binding.rs
└── federation_evidence.rs
```

Federation is a proposed integration capability.

The server shall not create an independent federation protocol or consensus algorithm.

### 50\. Distributed hosting

```text
distributed/
├── mod.rs
├── instance_identity.rs
├── deployment_context.rs
├── shared_state_binding.rs
├── partition_routing_binding.rs
├── authority_epoch_binding.rs
├── fencing_binding.rs
├── failover_binding.rs
├── load_distribution_binding.rs
└── distributed_readiness.rs
```

Distributed hosting shall allow multiple server instances to expose the same authoritative service safely.

Adding another Sync Server instance must not create another independent financial authority.

### 51\. Coordination

```text
coordination/
├── mod.rs
├── api_server.rs
├── local_runtime.rs
├── worker.rs
├── store_move.rs
├── maintenance_barrier.rs
├── migration_barrier.rs
├── deployment_transition.rs
└── compatibility_transition.rs
```

This directory shall coordinate application-level hosting boundaries.

It shall not duplicate the migration state machine owned by Store Move or the general-purpose hosting functionality of API Server.

### 52\. Resources

```text
resources/
├── mod.rs
├── workload_classification.rs
├── resource_requirements.rs
├── resource_policy_reference.rs
├── connection_budget_binding.rs
├── memory_budget_binding.rs
├── transfer_budget_binding.rs
├── storage_pressure_binding.rs
├── overload_response.rs
└── resource_report.rs
```

Resource requirements shall be declared to the shared runtime.

Operational budgets must be configurable and enforceable. They must not become arbitrary permanent limits on the number of Books, users or transactions Vimbai can support.

### 53\. Resilience

```text
resilience/
├── mod.rs
├── dependency_health.rs
├── degraded_mode.rs
├── failure_classification.rs
├── retry_policy_binding.rs
├── circuit_policy_binding.rs
├── isolation_binding.rs
├── pressure_response.rs
└── resilience_report.rs
```

The server shall coordinate existing resilience mechanisms.

It must not independently implement generic retry engines or circuit breakers if these are owned by the shared runtime.

### 54\. Recovery

```text
recovery/
├── mod.rs
├── startup_recovery.rs
├── interrupted_connection.rs
├── interrupted_stream.rs
├── uncertain_acknowledgement.rs
├── checkpoint_recovery_binding.rs
├── dependency_recovery.rs
├── authority_recovery_binding.rs
└── recovery_report.rs
```

Recovery shall distinguish transport failure from durable operation failure.

The server must not assume that a request failed merely because its response could not be delivered.

### 55\. Maintenance

```text
maintenance/
├── mod.rs
├── maintenance_context.rs
├── admission_control.rs
├── draining.rs
├── read_only_binding.rs
├── migration_coordination.rs
├── upgrade_coordination.rs
├── compatibility_validation.rs
└── maintenance_completion.rs
```

Maintenance shall support controlled deployment changes without corrupting in-flight synchronisation operations.

### 56\. Health

```text
health/
├── mod.rs
├── liveness.rs
├── readiness.rs
├── startup.rs
├── dependency_status.rs
├── degraded_status.rs
├── capability_status.rs
└── health_response.rs
```

Health endpoints must distinguish process availability from synchronisation readiness.

### 57\. Observability

```text
observability/
├── mod.rs
├── correlation.rs
├── logging_binding.rs
├── tracing_binding.rs
├── metrics_binding.rs
├── connection_metrics.rs
├── request_metrics.rs
├── stream_metrics.rs
├── synchronisation_metrics.rs
├── resource_metrics.rs
├── dependency_metrics.rs
└── redaction.rs
```

Operational measurements shall not expose financial payloads, authentication credentials or encryption keys.

Telemetry shall support local operation without mandatory external transmission.

### 58\. Events binding

```text
events_binding/
├── mod.rs
├── server_started.rs
├── server_ready.rs
├── server_degraded.rs
├── server_draining.rs
├── server_stopped.rs
├── synchronisation_completed.rs
├── synchronisation_interrupted.rs
└── publication.rs
```

These events describe host and synchronisation outcomes.

Business events must originate from their authoritative business operations.

### 59\. Administration

```text
administration/
├── mod.rs
├── administrative_context.rs
├── authorisation_binding.rs
├── server_status.rs
├── capability_status.rs
├── connection_status.rs
├── maintenance_binding.rs
├── configuration_reload.rs
└── diagnostic_binding.rs
```

Administrative interfaces shall be separately authorised.

Sync Server must not expose unrestricted administrative access through its public synchronisation surface.

### 60\. Compatibility

```text
compatibility/
├── mod.rs
├── legacy_cli.rs
├── legacy_environment.rs
├── legacy_surface.rs
├── legacy_router_binding.rs
├── legacy_storage_binding.rs
├── legacy_identity_binding.rs
├── protocol_versions.rs
├── client_versions.rs
└── deprecation.rs
```

Compatibility shall preserve existing supported clients without perpetuating insecure secret generation or unrestricted route exposure.

### 61\. Diagnostics and errors

```text
diagnostics/
├── mod.rs
├── startup_report.rs
├── configuration_report.rs
├── dependency_report.rs
├── connection_report.rs
├── surface_report.rs
├── support_bundle.rs
└── redaction.rs

errors/
├── mod.rs
├── server_error.rs
├── startup_error.rs
├── configuration_error.rs
├── listener_error.rs
├── authentication_error.rs
├── admission_error.rs
├── protocol_error.rs
├── synchronisation_error.rs
├── dependency_error.rs
├── shutdown_error.rs
└── mapping.rs
```

Errors shall provide useful recovery information without disclosing protected internal state.

### PART IV — NETWORK AND SYNCHRONISATION CONTRACTS

### 62\. Server lifecycle

```mermaid
stateDiagram-v2
    [*] --> Starting
    Starting --> Validating
    Validating --> Initialising
    Validating --> Failed
    Initialising --> Ready
    Initialising --> Failed
    Ready --> Running
    Running --> Degraded
    Degraded --> Running
    Running --> Maintenance
    Maintenance --> Running
    Running --> Draining
    Degraded --> Draining
    Maintenance --> Draining
    Draining --> Stopped
    Failed --> [*]
    Stopped --> [*]
```

Each lifecycle transition shall have explicit readiness conditions and failure behaviour.

The server must not report itself ready while required identity, storage, security or synchronisation dependencies remain unavailable.

### 63\. Synchronisation request lifecycle

* Accept a connection under the applicable transport policy.

* Identify the requested operation.

* Validate that the operation belongs to the synchronisation surface.

* Apply gateway request validation.

* Authenticate the principal.

* Resolve authoritative organisation, Book and device context.

* Obtain applicable security and access-control decisions.

* Apply workload admission and resource policies.

* Decode the request using authoritative wire contracts.

* Invoke the authorised application or Offline Sync operation.

* Obtain the authoritative operation outcome.

* Deliver acknowledgement, conflict or continuation information.

* Publish appropriate operational evidence.

The server shall not independently decide whether a financial transaction is valid.

### 64\. Narrow synchronisation surface

The current prefix-based surface shall evolve into an explicit capability-based surface.

| Operation family                  | Target availability                            |
| --------------------------------- | ---------------------------------------------- |
| Health                            | Approved public or protected health operations |
| Authentication                    | Explicitly approved identity operations        |
| Token renewal                     | Conditional on authoritative identity support  |
| Book discovery                    | Authorised                                     |
| Book creation                     | Only if explicitly approved for this host      |
| Book membership                   | Only approved membership operations            |
| Device registration               | Authorised                                     |
| Device status                     | Authorised                                     |
| Device revocation                 | Separately authorised                          |
| Entry push                        | Authorised                                     |
| Entry pull                        | Authorised                                     |
| Synchronisation resume            | Authorised                                     |
| Synchronisation status            | Authorised                                     |
| Snapshot exchange                 | Conditional                                    |
| Document content exchange         | Conditional                                    |
| Federation exchange               | Conditional                                    |
| Direct journal posting            | Prohibited                                     |
| General accounting calculations   | Prohibited                                     |
| General financial reporting       | Prohibited                                     |
| Payment execution                 | Prohibited                                     |
| General administrative operations | Prohibited on the public sync surface          |

An operation shall not be automatically exposed merely because its URL begins with an approved prefix.

### 65\. Route and method validation

The surface registry shall identify:

```text
ExposedOperation
├── authoritative_operation_id
├── route_reference
├── permitted_http_methods
├── protocol_versions
├── required_capability
├── authentication_requirement
├── authorisation_requirement
├── request_contract_reference
├── response_contract_reference
└── lifecycle_status
```

This is a host exposure descriptor, not a competing business service catalogue.

The actual routes and operation identifiers shall be derived from authoritative published contracts.

### 66\. Route canonicalisation

The gateway and wire boundaries shall provide consistent handling of:

* Percent-encoded paths.

* Duplicate separators.

* Trailing separators.

* Unexpected path components.

* Method overrides.

* Ambiguous headers.

* Unsupported protocol versions.

* Invalid content types.

* Malformed request bodies.

The surface check and actual router must interpret the same request consistently.

A request rejected by the surface must not become executable through alternative encoding or routing behaviour.

### 67\. Standalone operation

The current application explicitly supports operating without an external gateway.

This capability shall remain.

```mermaid
flowchart LR
    A[Device] --> B[Sync Server]
    B --> C[Gateway adapter enforcement]
    C --> D[Authorised application operation]
    D --> E[Offline Sync]
    E --> F[Database adapter]
```

Standalone operation shall not mean reduced authentication or security requirements.

### 68\. Gateway-hosted operation

```mermaid
flowchart LR
    A[Device] --> B[External gateway]
    B --> C[Sync Server]
    C --> D[Verified service context]
    D --> E[Application]
    E --> F[Offline Sync]
```

An external gateway may perform transport termination, routing and request validation.

Sync Server shall only trust upstream identity evidence when the gateway relationship is authenticated and authorised.

Arbitrary client-provided `X-User-Id` headers must not establish identity.

### 69\. Push operations

The existing push endpoint shall be preserved through compatibility:

```http
POST /books/{book_id}/entries/push
```

The server shall:

* Validate the request boundary.

* Establish authoritative context.

* Invoke the existing push operation.

* Return authoritative acceptance, duplicate or conflict information.

* Preserve cancellation and uncertain-outcome semantics.

Offline Sync and the database adapter shall determine which entries are durably accepted.

### 70\. Pull operations

The existing pull endpoint shall remain supported:

```http
GET /books/{book_id}/entries?since=0&limit=1000
```

The server shall bind the request to an authorised Book and device context.

Offline Sync shall determine sequence interpretation, continuation positions and available changes.

The server must not calculate a continuation position from the number of bytes transmitted or the number of entries requested.

### 71\. Bidirectional synchronisation

Where supported, a bidirectional session may combine push, pull and change notifications.

```mermaid
sequenceDiagram
    participant D as Device
    participant S as Sync Server
    participant O as Offline Sync
    participant DB as Database
    D->>S: Establish authorised session
    S->>O: Obtain sync state
    O-->>S: Authoritative position
    S-->>D: Session capabilities
    D->>S: Push pending entries
    S->>O: Execute authorised push
    O->>DB: Persist through storage contract
    DB-->>O: Durable outcome
    O-->>S: Acceptance result
    S-->>D: Acknowledgement
    D->>S: Pull subsequent entries
    S->>O: Request changes
    O-->>S: Entries and continuation
    S-->>D: Synchronisation response
```

Bidirectional hosting must not introduce a second synchronisation protocol implementation.

### 72\. Acknowledgement semantics

The server shall distinguish the following outcomes.

| Outcome        | Meaning                                                                  |
| -------------- | ------------------------------------------------------------------------ |
| Received       | Transport accepted the request                                           |
| Validated      | Request passed applicable validation                                     |
| Pending        | Authoritative processing remains incomplete                              |
| Accepted       | Authoritative service accepted the operation                             |
| Durably stored | Required persistence guarantee has been established                      |
| Already stored | Existing matching operation recognised                                   |
| Conflict       | Authoritative conflict detected                                          |
| Rejected       | Operation refused                                                        |
| Uncertain      | Final outcome requires reconciliation                                    |
| Applied        | Relevant authoritative application operation completed, where applicable |

These are conceptual distinctions. Their wire representation must be reconciled with the existing protocol.

An encrypted synchronisation entry being durably stored does not necessarily mean a journal has been posted.

### 73\. Duplicate delivery

Consider a device that sends five entries and loses its connection after the first three have been durably accepted.

First transmission

E1

E2

E3

E4

E5

Three accepted; two not yet accepted in this example.

Device retries all five entries

E1

E2

E3

E4

E5

Already stored

### 3

Newly accepted

### 2

Total stored

### 5

This behaviour is already specified by the existing integration tests.

The server shall preserve it while relying on authoritative Offline Sync and storage mechanisms.

Reusing an entry identifier with conflicting content must not automatically be treated as a successful identical retry.

### 74\. Conflict handling

| Conflict category                       | Required server behaviour                         |
| --------------------------------------- | ------------------------------------------------- |
| Stale record version                    | Return authoritative conflict                     |
| Identical duplicate                     | Return authoritative duplicate result             |
| Duplicate identity with changed content | Refuse or reconcile through authoritative service |
| Concurrent financial operation          | Delegate to applicable financial authority        |
| Concurrent nonfinancial update          | Apply authoritative conflict policy               |
| Revoked device                          | Refuse                                            |
| Revoked membership                      | Refuse                                            |
| Unknown operation classification        | Refuse or require authoritative classification    |
| Invalid authority epoch                 | Require appropriate reconciliation                |

The server shall not independently merge conflicting records.

In particular, last-write-wins must never be used by Sync Server to overwrite committed financial history.

### 75\. Resumable synchronisation

The server shall support interruption and reconnection through authoritative checkpoints.

A continuation reference must be associated with the relevant:

* Installation.

* Organisation and Book.

* Device or authorised replica.

* Protocol version.

* Synchronisation position.

* Authority epoch, where applicable.

* Security context.

A continuation reference from one Book must not grant access to another Book.

### 76\. Streaming

The server shall support bounded streaming where authoritative protocols provide it.

```mermaid
flowchart LR
    A[Device stream] --> B[Transport binding]
    B --> C[Bounded processing]
    C --> D[Offline Sync]
    D --> E[Authoritative storage]
    E --> F[Durable outcome]
    F --> G[Acknowledgement]
```

Streaming requirements include bounded memory consumption, backpressure, cancellation, resumable transfers, integrity validation and explicit completion.

An incomplete transport stream shall not be treated as a successfully completed logical batch.

### 77\. Synchronisation of large Books

A Book may contain millions or billions of historical records.

The server must not require every synchronisation operation to transfer the entire Book.

Supported strategies should include:

| Strategy                   | Purpose                                    |
| -------------------------- | ------------------------------------------ |
| Incremental pull           | Retrieve changes after a verified position |
| Incremental push           | Submit pending operations                  |
| Snapshot exchange          | Establish a supported baseline             |
| Resumable content transfer | Transfer large documents and attachments   |
| Partitioned exchange       | Transfer authorised independent partitions |
| Change notification        | Notify devices of available changes        |
| Reconciliation             | Resolve gaps and uncertain outcomes        |

The implementation and semantics of these strategies remain owned by Offline Sync and the relevant storage components.

### PART V — FINANCIAL INTEGRITY

### 78\. Relationship with Ledger Core

Sync Server shall never become another financial recording engine.

```text
Sync Server
    ↓
Application orchestration
    ↓
Authoritative financial operation, when required
    ↓
Ledger Core
    ↓
Database adapter
```

For an opaque encrypted replication operation, the server may be unable to inspect the underlying financial content.

It must therefore not claim that storing the encrypted entry proves double-entry correctness, monetary correctness or valid financial posting.

### 79\. Financial integrity requirements

| Requirement                     | Authoritative owner              |
| ------------------------------- | -------------------------------- |
| Double-entry validation         | Ledger Core                      |
| Journal immutability            | Ledger Core                      |
| Reversals                       | Ledger Core                      |
| Hash-chain verification         | Ledger Core                      |
| Exact monetary arithmetic       | Common and financial components  |
| Accounting recognition          | Accounting                       |
| Financial reporting             | Ledger Services and Reporting    |
| Period closure                  | Authoritative financial services |
| Financial operation permissions | Security and access control      |
| Replication conflict handling   | Offline Sync                     |
| Physical durability             | Database adapter                 |
| Network hosting                 | Sync Server                      |

Sync Server shall enforce the boundaries between these components.

### 80\. Encrypted replication versus authoritative financial execution

Two distinct operation models must remain explicit.

| Model                           | Server visibility                                                 | Meaning                                             |
| ------------------------------- | ----------------------------------------------------------------- | --------------------------------------------------- |
| Opaque encrypted replication    | Server may not decrypt the content                                | Store and exchange authorised encrypted information |
| Authoritative financial command | Applicable financial components can validate required information | Execute a permitted financial operation             |

The current Offline Sync implementation explicitly describes the first model.

The second model requires separately authorised application contracts.

The server shall not silently convert opaque encrypted payloads into financial commands.

### 81\. Immutable financial history

A committed financial journal entry must not be modified merely because a newer synchronisation message has arrived.

Corrections must follow authoritative financial correction procedures.

The server shall not:

* Overwrite posted journal entries.

* Recalculate historical monetary amounts.

* Change account classifications.

* Reopen closed financial periods.

* Generate independent reversal entries.

* Alter historical exchange rates.

* Resolve financial discrepancies through last-write-wins.

### 82\. Exact monetary preservation

Vimbai's established exact-money requirements shall apply to all applicable synchronisation interfaces.

Sync Server shall not convert exact monetary values into binary floating-point representations.

The six-decimal wire boundary shall be enforced by authoritative wire and monetary contracts where applicable. It must not be used as permission to round historical stored values.

### 83\. Offline financial authority

Offline operation does not automatically imply unrestricted authority to commit globally conflicting financial operations.

The applicable financial, security and Offline Sync components must determine whether an operation is:

* Locally committed under delegated authority.

* Pending authoritative acceptance.

* Replicated from an already committed history.

* Conflicting and requiring reconciliation.

* Prohibited under the current authority state.

The server shall communicate these distinctions accurately.

### 84\. Continuous financial reporting

Synchronisation should enable authorised installations to obtain updated financial information without waiting for month-end or year-end closing.

However, Sync Server shall not generate financial statements itself.

The authoritative reporting components must identify the committed state, replication position and applicable reporting parameters used to produce a report.

An installation that has not yet received all changes must not misrepresent its financial view as globally complete.

### PART VI — SECURITY AND PRIVACY

### 85\. Immediate JWT security correction

The existing `Options::secret()` implementation generates a fallback secret using system time:

```rust
let secret = format!(
    "{:032x}",
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|since| since.as_nanos())
        .unwrap_or_default()
);
```

System time is not an appropriate cryptographic secret generator.

The expanded server shall obtain signing and verification credentials through authoritative identity and security interfaces.

Production startup must fail safely when required credentials cannot be securely obtained.

### 86\. Credential isolation

The existing expression:

```rust
self.data_dir.with_file_name("jwt_secret")
```

replaces the final path component instead of placing the file inside the specified data directory.

Different installations using sibling data directories may consequently resolve to the same secret path.

The corrected architecture shall use explicitly scoped, protected credential references.

The server must not unintentionally share signing credentials between unrelated installations.

### 87\. Authentication

The server shall integrate applicable identity capabilities:

| Capability             | Requirement                               |
| ---------------------- | ----------------------------------------- |
| User authentication    | Authoritative identity verification       |
| Device authentication  | Verified device context                   |
| Service authentication | Verified service identity                 |
| Session validation     | Current session authority                 |
| Token validation       | Authoritative token verification          |
| Token expiration       | Enforced                                  |
| Revocation             | Enforced                                  |
| MFA                    | Enforced when required                    |
| Credential rotation    | Supported through identity infrastructure |
| Federation identity    | Explicit trust relationship               |

The server shall not implement a second authentication system.

### 88\. Zero-trust request enforcement

1

Authentication

Who is requesting the operation?

2

Device authority

Which authorised device or replica is involved?

3

Tenancy

Which organisation and Book are involved?

4

Access control

Is this principal permitted to perform the operation?

5

Security policy

Are contextual requirements satisfied?

6

Execution

Can the authoritative operation proceed?

No individual request header shall bypass these applicable trust boundaries.

### 89\. End-to-end encryption

The current Offline Sync design states that the server does not receive the Book's decryption key.

That property shall be preserved for the opaque encrypted replication model.

| Information              | Server handling                                    |
| ------------------------ | -------------------------------------------------- |
| Encrypted Book entries   | Store and exchange through authoritative service   |
| Wrapped invitation keys  | Handle through approved key-distribution contracts |
| Plaintext Book keys      | Must not be unnecessarily exposed to server        |
| Transport credentials    | Protected authoritative references                 |
| Financial payloads       | No unauthorised logging or inspection              |
| Synchronisation metadata | Minimise exposure and validate authority           |

Encryption does not remove the need for membership checks, device authorisation, replay protection or metadata privacy.

### 90\. Transport security

Transport protection shall support applicable deployment requirements, including TLS termination through an authorised gateway or an appropriately protected direct listener.

The server shall validate trusted proxy relationships.

Untrusted network deployments must not rely solely on plaintext HTTP and bearer tokens.

Cryptographic algorithms and certificate management remain outside the application's business logic.

### 91\. Device revocation

Revoking a device shall prevent subsequent unauthorised synchronisation.

Long-lived connections must not retain indefinite authority after revocation.

The server shall integrate applicable revalidation and session termination mechanisms.

Revocation cannot retroactively erase information that a previously authorised device has already decrypted or copied.

### 92\. Membership revocation

When a user's Book membership changes, the server shall respect the authoritative result.

Applicable consequences may include:

* Refusing new push operations.

* Refusing new pull operations.

* Terminating subscriptions.

* Invalidating applicable sessions.

* Requiring key rotation through authoritative components.

* Recording appropriate evidence.

The server shall not independently modify Book membership or distribute replacement keys.

### 93\. Replay protection

Replay protection shall distinguish legitimate retry from unauthorised replay.

A lost network acknowledgement may require a client to resend an operation. That retry must remain safe.

An expired credential, revoked device or conflicting operation identity must not become valid merely because the request was previously accepted.

### 94\. Metadata privacy

Even encrypted payloads can expose information through metadata.

The server shall protect applicable:

* Book identities.

* Device identities.

* Membership relationships.

* Record keys.

* Synchronisation timestamps.

* Transfer sizes.

* Connection addresses.

* Activity patterns.

Diagnostic and operational interfaces must not disclose these details to unauthorised parties.

### 95\. Threat model

| Threat                                    | Required protection                                  |
| ----------------------------------------- | ---------------------------------------------------- |
| Predictable JWT secret                    | Secure authoritative credential provisioning         |
| Forged user header                        | Gateway sanitisation and verified identity           |
| Stolen token                              | Expiration, revocation and applicable device binding |
| Cross-Book request                        | Authoritative scope validation                       |
| Forged device identifier                  | Device authentication and authorisation              |
| Route bypass                              | Exact operation and method enforcement               |
| Malformed protocol message                | Authoritative validation                             |
| Financial operation disguised as metadata | Trusted operation classification                     |
| Duplicate operation                       | Authoritative idempotency                            |
| Conflicting payload under reused identity | Conflict detection and reconciliation                |
| Oversized request                         | Configurable resource admission                      |
| Connection exhaustion                     | Runtime and gateway resource governance              |
| Slow or interrupted transfer              | Timeouts, cancellation and backpressure              |
| Unauthorised subscription                 | Scope validation and revocation                      |
| Compromised federation peer               | Explicit trust and authority checks                  |
| Credential leakage through logs           | Redaction                                            |
| Split-brain authority                     | Authoritative fencing                                |
| Unverified destination after migration    | Store Move and deployment readiness integration      |

### PART VII — OFFLINE, DISTRIBUTED AND FEDERATED OPERATION

### 96\. Offline-first operation

Vimbai must remain usable when Sync Server is unavailable.

Local Runtime shall continue supported local operations according to applicable authority and financial rules.

Sync Server shall provide reconnection and synchronisation when connectivity becomes available.

Devices operate locally and exchange authorised changes when connectivity permits.

The server is not a mandatory dependency for every local transaction.

### 97\. Low-bandwidth operation

The application shall support constrained network environments through authoritative protocol capabilities.

| Network condition        | Required behaviour                                 |
| ------------------------ | -------------------------------------------------- |
| Intermittent mobile data | Resumable exchanges                                |
| Low bandwidth            | Incremental transfer                               |
| High latency             | Efficient batching                                 |
| Frequent disconnection   | Durable continuation                               |
| Expensive connectivity   | Avoid unnecessary retransmission                   |
| Local Wi-Fi              | Supported local hosting                            |
| No internet              | Local network or portable exchange where supported |

Compression, batching and transfer optimisation shall reuse authoritative implementations.

### 98\. Power-constrained environments

Sync Server and its clients shall accommodate interrupted power availability.

A sudden power failure must not cause the server to acknowledge undurable information as committed.

The server shall integrate durable storage, resumable synchronisation and controlled startup recovery.

### 99\. Self-hosting

Users and organisations shall be able to operate supported Sync Server deployments on infrastructure they control.

```text
Self-hosted installation
├── Sync Server
├── Authoritative identity and security
├── Application services
├── Offline Sync
├── Database adapter
└── Protected storage
```

Self-hosted operation shall not require mandatory central Vimbai authentication or telemetry unless an explicitly selected service depends on it.

### 100\. Horizontal scaling

Multiple Sync Server instances may serve the same authoritative installation.

Authorised devices

Gateway / load distribution

Instance A

Instance B

Instance N

Shared authoritative services and storage

Identity · Offline Sync · Security · Durable state

Durable replication state must not exist exclusively in the memory of one server instance.

The server shall not require sticky sessions for correctness unless a supported protocol explicitly requires connection affinity and provides safe recovery.

### 101\. Distributed authority

The server shall integrate authoritative mechanisms for:

* Partition ownership.

* Authority epochs.

* Fencing.

* Replica identity.

* Failover.

* Reconciliation.

* Installation transitions.

It must not independently implement distributed consensus.

Network partitioning must not silently create two unrestricted authorities over the same financial history.

### 102\. Federation

Independent Vimbai installations may establish authorised federation relationships.

```text
Installation A
├── Independent authority
├── Sync Server
└── Authorised federation interface
            ↕
Installation B
├── Independent authority
├── Sync Server
└── Authorised federation interface
```

Federation shall preserve the sovereignty of each installation.

Trust in one installation must not automatically grant unrestricted access to every Book hosted by that installation.

### 103\. Failure isolation

A synchronisation failure affecting one Book shall not unnecessarily disable unrelated Books.

| Failure scope            | Intended containment                                |
| ------------------------ | --------------------------------------------------- |
| Individual connection    | Connection                                          |
| Device authentication    | Device or session                                   |
| Book conflict            | Affected Book operation                             |
| Tenant resource pressure | Affected tenant where enforceable                   |
| Corrupted replica        | Affected replica                                    |
| Federation peer failure  | Affected peer relationship                          |
| Shared database outage   | Dependent operations                                |
| Shared identity outage   | Operations requiring unavailable identity authority |

Failure isolation must reflect actual infrastructure boundaries. A shared database outage may affect multiple Books and cannot be eliminated by application design alone.

### PART VIII — DOCUMENT AND CONTENT SYNCHRONISATION

### 104\. Universal document coverage

Sync Server shall support authorised synchronisation of document information through the authoritative Documents platform and domain contracts.

| Document family         | Examples                                                     |
| ----------------------- | ------------------------------------------------------------ |
| Sales                   | Quotations, invoices, receipts and credit notes              |
| Procurement             | Requisitions, RFQs, purchase orders and goods received notes |
| Accounting              | Journals, vouchers and financial statements                  |
| Inventory               | Stock cards, transfer notes and valuation reports            |
| Human resources         | Employment records and agreements                            |
| Payroll                 | Payslips and payroll registers                               |
| Legal                   | Contracts and legal evidence                                 |
| Governance              | Resolutions, minutes and policies                            |
| Taxation                | Returns and supporting schedules                             |
| Banking                 | Statements and reconciliation records                        |
| Treasury                | Cash positions and funding documents                         |
| Assets                  | Registers, inspections and disposal records                  |
| Budgeting               | Budgets, forecasts and variance reports                      |
| Manufacturing           | Production and material records                              |
| Transport               | Tickets, manifests, waybills and delivery evidence           |
| Insurance               | Policies and claims                                          |
| Actuarial               | Valuations and supporting schedules                          |
| Audit                   | Working papers and findings                                  |
| Risk and compliance     | Assessments and compliance evidence                          |
| Projects                | Project plans and expenditure records                        |
| Government              | Public financial and administrative documents                |
| Community and nonprofit | Contributions, grants and donation records                   |
| Personal and household  | Receipts and personal financial records                      |
| General administration  | Forms, correspondence and attachments                        |

These document families shall not be hardcoded into Sync Server.

Adding a new document type should not require rewriting the server.

### 105\. Document synchronisation boundaries

The server shall preserve applicable:

* Document identities.

* Revision references.

* Content references.

* Attachment relationships.

* Signatures and signature evidence.

* Retention references.

* Legal holds.

* Access restrictions.

* Financial references.

Document semantics and revision conflict policies remain authoritative in Documents and the relevant business domains.

### 106\. Large attachments

Large attachments shall use supported bounded transfer mechanisms.

The application must not load an entire large document or archive into memory merely to transmit it.

The server shall coordinate chunked transfer, continuation and integrity verification through authoritative content and wire contracts.

### 107\. OCR+ and multimodal information

Vimbai may synchronise information produced by OCR+, document recognition and multimodal processing.

Sync Server shall transfer authorised outputs and content references.

It shall not:

* Perform OCR.

* Interpret scanned invoices.

* Recognise handwriting.

* Extract accounting transactions.

* Run multimodal inference.

* Generate financial postings from uploaded documents.

These responsibilities belong to Multimodal and authoritative application operations.

### 108\. Portable formats

The server shall integrate applicable portable formats where their authoritative implementations become available.

| Format     | Owner                         |
| ---------- | ----------------------------- |
| .vbook     | Books                         |
| .vbooks    | Books                         |
| .vbackup   | Backup infrastructure         |
| .vdelta    | Authoritative change exchange |
| .vdoc      | Documents                     |
| .vtemplate | Document templates            |

Sync Server shall not invent competing portable formats.

### PART IX — RUNTIME, RESILIENCE AND RECOVERY

### 109\. Shared runtime integration

At the verified repository baseline, `crates/platform/runtime/` is a design-only component.

The migration towards it shall therefore proceed incrementally.

| Stage                    | Approach                                                  |
| ------------------------ | --------------------------------------------------------- |
| Existing                 | Preserve Tokio runtime construction                       |
| Transitional             | Isolate runtime bootstrap behind a narrow host interface  |
| Shared runtime available | Integrate authoritative execution interfaces              |
| Verified migration       | Remove redundant bootstrap logic                          |
| Final architecture       | Sync Server declares workloads; Runtime governs execution |

No fabricated dependency or unimplemented runtime API shall be introduced merely to match the target directory structure.

### 110\. Workload classification

Sync Server shall declare applicable workload characteristics.

| Workload               | Characteristics                   |
| ---------------------- | --------------------------------- |
| Authentication request | Security-sensitive, bounded       |
| Small push             | Interactive, durability-sensitive |
| Incremental pull       | Interactive, streaming-capable    |
| Large snapshot         | Resource-intensive                |
| Document upload        | Streaming, resumable              |
| Document download      | Streaming                         |
| Federation exchange    | Distributed, authority-sensitive  |
| Reconciliation         | Potentially long-running          |
| Health request         | Lightweight                       |
| Maintenance operation  | Privileged                        |

The shared runtime shall determine execution, scheduling and resource allocation.

### 111\. Resource awareness

The application shall operate within available:

* CPU capacity.

* Memory.

* Network bandwidth.

* Storage capacity.

* Connection capacity.

* Database resources.

* Energy and power constraints.

* Applicable organisational resource policies.

Operational limits shall be configurable and appropriate to infrastructure capacity.

Removing hardcoded business limits does not mean allowing unbounded memory allocation or unlimited unauthenticated requests.

### 112\. Backpressure

When authoritative services cannot keep pace with incoming requests, Sync Server shall apply supported backpressure.

It shall avoid accepting unlimited work into process memory.

A temporary overload should produce an explicit recoverable outcome rather than silent data loss.

### 113\. Graceful shutdown

```mermaid
flowchart TD
    A[Shutdown requested] --> B[Stop new admission]
    B --> C[Drain active requests]
    C --> D[Resolve durable outcomes]
    D --> E[Terminate subscriptions]
    E --> F[Close listeners]
    F --> G[Release dependencies]
    G --> H[Publish shutdown outcome]
```

If an operation cannot complete within the authorised shutdown policy, its outcome must remain recoverable through authoritative idempotency and checkpoint contracts.

### 114\. Failure recovery

| Failure                       | Required behaviour                                         |
| ----------------------------- | ---------------------------------------------------------- |
| Client disconnects            | Preserve authoritative operation state                     |
| Response lost                 | Allow safe retry                                           |
| Server process crashes        | Recover from durable state                                 |
| Database unavailable          | Refuse or defer affected operations                        |
| Identity provider unavailable | Fail closed for operations requiring unavailable authority |
| Security decision unavailable | Refuse protected operations                                |
| Storage exhausted             | Stop accepting affected durable writes                     |
| Network partition             | Respect authority and fencing rules                        |
| Invalid continuation          | Require authoritative recovery                             |
| Corrupted content             | Quarantine or refuse                                       |
| Replica falls behind          | Resume or obtain supported baseline                        |
| Deployment interrupted        | Reconcile actual service and authority state               |

### 115\. Self-healing integration

The server may integrate authoritative mechanisms for restarting failed connections, restoring service availability and recovering interrupted workloads.

It must not automatically alter financial records, override conflict decisions or weaken authorisation requirements to restore availability.

### 116\. Coordination with Store Move

During storage migration, Sync Server shall participate in supported maintenance and authority-transition procedures.

```mermaid
flowchart TD
    A[Store Move requests barrier] --> B[Sync Server stops affected admission]
    B --> C[Resolve in-flight operations]
    C --> D[Offline Sync establishes final position]
    D --> E[Store Move verifies destination]
    E --> F[Authorised authority transition]
    F --> G[Sync Server binds verified destination]
    G --> H[Resume authorised synchronisation]
```

The server shall not implement the storage migration itself.

Pending offline operations must remain accounted for during cutover.

### 117\. Upgrade compatibility

Rolling upgrades shall be supported only where protocol, storage and authority compatibility permit them.

A newer server must not silently reinterpret an older client's financial payload.

Where compatibility cannot be maintained, the server shall communicate the required upgrade or supported recovery path.

### PART X — CONFIGURATION AND DEPLOYMENT

### 118\. Configuration precedence

The proposed precedence shall be:

```text
Authoritative mandatory security requirements
    ↓
Explicit authorised CLI configuration
    ↓
Deployment environment configuration
    ↓
Configuration file
    ↓
Safe application defaults
```

Mandatory security requirements cannot be overridden by a lower-level configuration source.

The existing `VIMBAI_SYNC_ADDR` behaviour shall be preserved.

### 119\. Proposed configuration example

```toml
version = 1

[server]
instance_ref = "sync-instance"
mode = "standalone"

[network]
bind = "127.0.0.1:8100"
transport_policy_ref = "sync-transport"

[storage]
backend_ref = "authoritative-storage"
durability_policy_ref = "sync-durability"

[identity]
provider_ref = "authoritative-identity"
credential_ref = "sync-service-credential"

[security]
policy_ref = "sync-security"
trusted_gateway_ref = "approved-gateway"

[surface]
manifest_ref = "sync-server-operations"

[runtime]
policy_ref = "sync-workloads"

[resources]
policy_ref = "sync-resource-policy"

[observability]
policy_ref = "local-operational-evidence"

[maintenance]
policy_ref = "sync-maintenance"
```

This is a proposed configuration model, not an existing supported configuration file.

### 120\. Configuration directory

```text
configuration/
├── README.md
├── defaults.toml
├── sync-server.example.toml
│
├── network/
│   ├── loopback.toml
│   ├── protected-listener.example.toml
│   └── gateway-hosted.example.toml
│
├── storage/
│   ├── local.example.toml
│   └── deployment.example.toml
│
├── security/
│   ├── identity.example.toml
│   └── transport.example.toml
│
└── environments/
    ├── development.toml
    ├── testing.toml
    └── production.example.toml
```

Production configuration shall require explicit durable storage and appropriate credentials.

### 121\. Storage deployment model

The current Sync Server sets `VIMBAI_STORE_FILE` to a JSON file path.

The target deployment architecture shall reconcile this behaviour with ADR-007 and the database adapter's authoritative backend-selection policy.

| Backend    | Intended role                                         |
| ---------- | ----------------------------------------------------- |
| SQLite     | Supported embedded or local storage where appropriate |
| PostgreSQL | Authoritative deployment storage                      |
| JSON file  | Legacy or compatibility use                           |
| Neo4j      | Legacy migration source                               |
| In-memory  | Testing where explicitly supported                    |

Sync Server must not independently select a conflicting production backend.

The effective backend currently selected by `api::router()` under every environment configuration requires further dependency inspection.

### 122\. Deployment directory

```text
deployment/
├── README.md
│
├── standalone/
│   ├── configuration.example.toml
│   └── deployment.md
│
├── gateway-hosted/
│   ├── configuration.example.toml
│   └── deployment.md
│
├── local-network/
│   ├── configuration.example.toml
│   └── deployment.md
│
├── self-hosted/
│   ├── configuration.example.toml
│   └── deployment.md
│
├── container/
│   ├── deployment.md
│   └── health-probes.md
│
├── distributed/
│   ├── deployment.md
│   ├── load-distribution.md
│   └── rolling-upgrades.md
│
└── federation/
    ├── deployment.md
    └── trust-configuration.md
```

Existing repository-level deployment manifests must be reused or updated rather than duplicated unnecessarily.

### 123\. Health endpoints

The existing `/health` endpoint shall remain compatible.

The expanded architecture should distinguish:

| Health category   | Meaning                                        |
| ----------------- | ---------------------------------------------- |
| Liveness          | Process is running                             |
| Startup           | Required startup stages completed              |
| Readiness         | Server can accept applicable sync operations   |
| Degraded          | Some supported capabilities are unavailable    |
| Dependency health | Protected component status                     |
| Maintenance       | Admission restricted for controlled operations |

Detailed dependency diagnostics shall be protected from unauthorised disclosure.

### PART XI — DOCUMENTATION ARCHITECTURE

### 124\. Master documents

```text
AGENTS.md
README.md
CHANGELOG.md
SYNC-SERVER-DESIGN.md
SYNC-SERVER-CONTRACT.md
```

| Document                | Responsibility                                     |
| ----------------------- | -------------------------------------------------- |
| AGENTS.md               | Application-specific engineering requirements      |
| README.md               | Supported capabilities, installation and operation |
| CHANGELOG.md            | Compatibility and version history                  |
| SYNC-SERVER-DESIGN.md   | Complete application architecture                  |
| SYNC-SERVER-CONTRACT.md | Normative application guarantees                   |

The component-specific `AGENTS.md` shall not weaken repository-wide engineering requirements.

### 125\. Normative contracts

```text
contracts/
├── HOSTING-CONTRACT.md
├── BOOTSTRAP-CONTRACT.md
├── CONFIGURATION-CONTRACT.md
├── LIFECYCLE-CONTRACT.md
├── LISTENER-CONTRACT.md
├── SURFACE-CONTRACT.md
├── ROUTING-CONTRACT.md
├── TRANSPORT-CONTRACT.md
├── CONNECTION-CONTRACT.md
├── SESSION-CONTRACT.md
├── NEGOTIATION-CONTRACT.md
├── ADMISSION-CONTRACT.md
├── REQUEST-CONTRACT.md
├── RESPONSE-CONTRACT.md
├── PUSH-HOSTING-CONTRACT.md
├── PULL-HOSTING-CONTRACT.md
├── STREAMING-CONTRACT.md
├── SUBSCRIPTION-CONTRACT.md
├── CONTENT-BINDING-CONTRACT.md
├── DEVICE-BINDING-CONTRACT.md
├── BOOK-BINDING-CONTRACT.md
├── IDENTITY-BINDING-CONTRACT.md
├── ACCESS-CONTROL-BINDING-CONTRACT.md
├── SECURITY-BINDING-CONTRACT.md
├── TENANCY-BINDING-CONTRACT.md
├── APPLICATION-BINDING-CONTRACT.md
├── OFFLINE-SYNC-BINDING-CONTRACT.md
├── GATEWAY-BINDING-CONTRACT.md
├── WIRE-BINDING-CONTRACT.md
├── STORAGE-BINDING-CONTRACT.md
├── RUNTIME-BINDING-CONTRACT.md
├── FEDERATION-BINDING-CONTRACT.md
├── DISTRIBUTED-HOSTING-CONTRACT.md
├── RESOURCE-CONTRACT.md
├── RESILIENCE-CONTRACT.md
├── RECOVERY-CONTRACT.md
├── MAINTENANCE-CONTRACT.md
├── HEALTH-CONTRACT.md
├── OBSERVABILITY-CONTRACT.md
└── COMPATIBILITY-CONTRACT.md
```

These contracts shall specify server-side obligations rather than reproduce the full contracts of other crates.

### 126\. Machine-readable specifications

```text
specifications/
├── configuration/
│   └── sync-server.schema.json
│
├── surface/
│   ├── exposed-operation.schema.json
│   └── surface-manifest.schema.json
│
├── hosting/
│   ├── server-capabilities.schema.json
│   └── listener-descriptor.schema.json
│
├── lifecycle/
│   └── server-state.schema.json
│
├── connections/
│   └── connection-status.schema.json
│
├── sessions/
│   └── transport-session.schema.json
│
├── negotiation/
│   └── negotiation-result.schema.json
│
├── health/
│   ├── readiness.schema.json
│   └── health-status.schema.json
│
├── administration/
│   └── maintenance-request.schema.json
│
└── diagnostics/
    ├── startup-report.schema.json
    └── diagnostic-report.schema.json
```

Canonical push, pull, conflict, ledger and document schemas shall be referenced from their authoritative owners rather than duplicated here.

### 127\. Comprehensive design documentation

```text
docs/
├── RESPONSIBILITY_BOUNDARIES.md
├── DEPENDENCY_CONTRACT.md
├── ARCHITECTURE.md
├── DATA_MODEL.md
├── INVARIANTS.md
├── IMPLEMENTATION_PLAN.md
├── MIGRATION.md
├── VERIFICATION.md
├── READINESS.md
│
├── architecture/
│   ├── APPLICATION_COMPOSITION.md
│   ├── HOSTING_ARCHITECTURE.md
│   ├── SERVICE_SURFACE.md
│   ├── REQUEST_LIFECYCLE.md
│   ├── CONNECTION_LIFECYCLE.md
│   ├── SESSION_LIFECYCLE.md
│   ├── STREAMING_ARCHITECTURE.md
│   ├── DISTRIBUTED_HOSTING.md
│   ├── FAILURE_ISOLATION.md
│   └── TRUST_BOUNDARIES.md
│
├── synchronisation/
│   ├── PUSH_HOSTING.md
│   ├── PULL_HOSTING.md
│   ├── BIDIRECTIONAL_HOSTING.md
│   ├── ACKNOWLEDGEMENT_SEMANTICS.md
│   ├── CONTINUATION_BINDING.md
│   ├── DUPLICATE_DELIVERY.md
│   ├── CONFLICT_RESPONSE.md
│   ├── SNAPSHOT_HOSTING.md
│   ├── CONTENT_TRANSFER.md
│   └── OFFLINE_RECONNECTION.md
│
├── integration/
│   ├── COMMON_INTEGRATION.md
│   ├── RUNTIME_INTEGRATION.md
│   ├── APPLICATION_INTEGRATION.md
│   ├── OFFLINE_SYNC_INTEGRATION.md
│   ├── LEDGER_CORE_BOUNDARY.md
│   ├── LEDGER_SERVICES_BOUNDARY.md
│   ├── ACCOUNTING_BOUNDARY.md
│   ├── DATABASE_INTEGRATION.md
│   ├── GATEWAY_INTEGRATION.md
│   ├── WIRE_INTEGRATION.md
│   ├── SECURITY_INTEGRATION.md
│   ├── IDENTITY_INTEGRATION.md
│   ├── RBAC_INTEGRATION.md
│   ├── ABAC_INTEGRATION.md
│   ├── TENANCY_INTEGRATION.md
│   ├── BOOKS_INTEGRATION.md
│   ├── DOCUMENTS_INTEGRATION.md
│   ├── MULTIMODAL_BOUNDARY.md
│   ├── EVENTS_INTEGRATION.md
│   ├── CACHE_INTEGRATION.md
│   ├── ADMIN_INTEGRATION.md
│   ├── FEDERATION_INTEGRATION.md
│   ├── API_SERVER_INTEGRATION.md
│   ├── LOCAL_RUNTIME_INTEGRATION.md
│   ├── WORKER_INTEGRATION.md
│   └── STORE_MOVE_INTEGRATION.md
│
├── financial/
│   ├── FINANCIAL_AUTHORITY.md
│   ├── OPAQUE_REPLICATION.md
│   ├── JOURNAL_IMMUTABILITY.md
│   ├── EXACT_MONETARY_PRESERVATION.md
│   ├── OFFLINE_FINANCIAL_AUTHORITY.md
│   ├── FINANCIAL_CONFLICT_BOUNDARY.md
│   └── REPORTING_FRESHNESS.md
│
├── security/
│   ├── THREAT_MODEL.md
│   ├── AUTHENTICATION.md
│   ├── AUTHORISATION.md
│   ├── ZERO_TRUST.md
│   ├── JWT_CREDENTIAL_MIGRATION.md
│   ├── KEY_ISOLATION.md
│   ├── TRANSPORT_SECURITY.md
│   ├── TRUSTED_GATEWAYS.md
│   ├── HEADER_SANITISATION.md
│   ├── DEVICE_AUTHORITY.md
│   ├── MEMBERSHIP_REVOCATION.md
│   ├── SESSION_REVOCATION.md
│   ├── REPLAY_PROTECTION.md
│   ├── END_TO_END_ENCRYPTION.md
│   ├── TENANT_ISOLATION.md
│   ├── METADATA_PRIVACY.md
│   └── DIAGNOSTIC_REDACTION.md
│
├── operations/
│   ├── INSTALLATION.md
│   ├── CONFIGURATION.md
│   ├── CLI_USAGE.md
│   ├── STARTUP.md
│   ├── SHUTDOWN.md
│   ├── HEALTH_MONITORING.md
│   ├── MAINTENANCE.md
│   ├── SELF_HOSTING.md
│   ├── LOCAL_NETWORK_HOSTING.md
│   ├── DISTRIBUTED_DEPLOYMENT.md
│   ├── RESOURCE_GOVERNANCE.md
│   ├── LOW_BANDWIDTH_OPERATION.md
│   ├── ROLLING_UPGRADES.md
│   ├── STORAGE_TRANSITION.md
│   └── TROUBLESHOOTING.md
│
├── compatibility/
│   ├── EXISTING_CLI.md
│   ├── EXISTING_ENVIRONMENT.md
│   ├── EXISTING_ROUTES.md
│   ├── EXISTING_API_HANDLERS.md
│   ├── EXISTING_STORAGE_BOOTSTRAP.md
│   ├── PROTOCOL_COMPATIBILITY.md
│   └── CLIENT_UPGRADE_POLICY.md
│
├── verification/
│   ├── TEST_STRATEGY.md
│   ├── PROCESS_LEVEL_VERIFICATION.md
│   ├── ROUTE_ISOLATION.md
│   ├── SECURITY_VERIFICATION.md
│   ├── SYNCHRONISATION_CONFORMANCE.md
│   ├── MULTI_DEVICE_CONCURRENCY.md
│   ├── FAILURE_RECOVERY.md
│   ├── STREAMING_VERIFICATION.md
│   ├── RESOURCE_VERIFICATION.md
│   └── RELEASE_ACCEPTANCE.md
│
├── evidence/
│   ├── REPOSITORY_BASELINE.md
│   ├── EXISTING_FILE_MAPPING.md
│   ├── DEPENDENCY_RECONCILIATION.md
│   ├── ADR_RECONCILIATION.md
│   ├── IMPLEMENTATION_EVIDENCE.md
│   └── VERIFICATION_EVIDENCE.md
│
└── components/
    ├── foundation/
    ├── cli/
    ├── configuration/
    ├── bootstrap/
    ├── lifecycle/
    ├── hosting/
    ├── listeners/
    ├── surface/
    ├── routing/
    ├── transport/
    ├── protocol_binding/
    ├── connections/
    ├── sessions/
    ├── negotiation/
    ├── admission/
    ├── request/
    ├── response/
    ├── synchronisation/
    ├── streaming/
    ├── subscriptions/
    ├── content_binding/
    ├── device_binding/
    ├── book_binding/
    ├── identity_binding/
    ├── access_control_binding/
    ├── security_binding/
    ├── tenancy_binding/
    ├── application_binding/
    ├── offline_sync_binding/
    ├── gateway_binding/
    ├── wire_binding/
    ├── storage_binding/
    ├── runtime_binding/
    ├── federation_binding/
    ├── distributed/
    ├── coordination/
    ├── resources/
    ├── resilience/
    ├── recovery/
    ├── maintenance/
    ├── health/
    ├── observability/
    ├── events_binding/
    ├── administration/
    ├── compatibility/
    ├── diagnostics/
    └── errors/
```

The `docs/components/` hierarchy shall mirror every substantive source module and nested directory.

### 128\. Operational runbooks

```text
runbooks/
├── FIRST_START.md
├── SECURE_CREDENTIAL_PROVISIONING.md
├── CREDENTIAL_ROTATION.md
├── STANDALONE_DEPLOYMENT.md
├── GATEWAY_HOSTED_DEPLOYMENT.md
├── LOCAL_NETWORK_DEPLOYMENT.md
├── SELF_HOSTED_DEPLOYMENT.md
├── DEVICE_RECONNECTION.md
├── DEVICE_REVOCATION.md
├── INTERRUPTED_SYNCHRONISATION.md
├── DATABASE_UNAVAILABLE.md
├── IDENTITY_UNAVAILABLE.md
├── STORAGE_EXHAUSTION.md
├── NETWORK_PARTITION.md
├── RESOURCE_PRESSURE.md
├── GRACEFUL_SHUTDOWN.md
├── ROLLING_UPGRADE.md
├── STORE_MOVE_CUTOVER.md
├── FEDERATION_PEER_FAILURE.md
└── SECURITY_INCIDENT.md
```

Runbooks shall use verified supported interfaces and identify prerequisites explicitly.

### 129\. Per-file documentation standard

Every substantive source file shall have a corresponding design contract.

| Section           | Required content                              |
| ----------------- | --------------------------------------------- |
| Purpose           | Reason the file exists                        |
| Status            | Proposed, implemented, verified or deprecated |
| Ownership         | Authoritative responsibility                  |
| Scope             | Included responsibilities                     |
| Non-scope         | Prohibited duplicated responsibilities        |
| Dependencies      | Permitted dependencies                        |
| Consumers         | Expected callers                              |
| Interfaces        | Public and internal contracts                 |
| Inputs            | Accepted information                          |
| Outputs           | Produced information                          |
| Preconditions     | Required initial conditions                   |
| Postconditions    | Required resulting conditions                 |
| Invariants        | Conditions that must remain true              |
| State             | Applicable lifecycle and ownership            |
| Algorithms        | Host-specific processing                      |
| Persistence       | Authoritative storage interactions            |
| Atomicity         | Applicable boundaries                         |
| Concurrency       | Ordering and execution                        |
| Idempotency       | Repeated-operation behaviour                  |
| Determinism       | Reproducibility requirements                  |
| Security          | Trust and authorisation                       |
| Privacy           | Information protection                        |
| Offline operation | Disconnected behaviour                        |
| Scalability       | Resource and workload considerations          |
| Failure handling  | Failure classifications                       |
| Recovery          | Safe continuation                             |
| Compatibility     | Existing interface preservation               |
| Observability     | Operational evidence                          |
| Testing           | Verification requirements                     |
| Acceptance        | Completion criteria                           |
| Freeze criteria   | Stability requirements                        |
| Traceability      | Related requirements and contracts            |

Inapplicable sections shall be explicitly identified.

### PART XII — TESTING AND VERIFICATION

### 130\. Expanded test architecture

```text
tests/
├── sync_scenarios.rs
│
├── support/
│   ├── mod.rs
│   ├── process_host.rs
│   ├── test_client.rs
│   ├── test_identity.rs
│   ├── test_book.rs
│   ├── test_device.rs
│   ├── temporary_storage.rs
│   └── failure_injection.rs
│
├── configuration/
│   ├── environment_address.rs
│   ├── cli_precedence.rs
│   ├── invalid_configuration.rs
│   └── durable_storage_required.rs
│
├── startup/
│   ├── listener_binding.rs
│   ├── dynamic_port.rs
│   ├── dependency_readiness.rs
│   ├── missing_credentials.rs
│   └── startup_failure.rs
│
├── surface/
│   ├── allowed_operations.rs
│   ├── denied_operations.rs
│   ├── method_restrictions.rs
│   ├── encoded_paths.rs
│   ├── prefix_collision.rs
│   └── no_journal_posting.rs
│
├── security/
│   ├── secure_credentials.rs
│   ├── credential_isolation.rs
│   ├── configured_secret.rs
│   ├── forged_user_header.rs
│   ├── untrusted_gateway.rs
│   ├── expired_token.rs
│   ├── revoked_token.rs
│   ├── revoked_device.rs
│   ├── revoked_membership.rs
│   ├── cross_book_access.rs
│   ├── cross_tenant_access.rs
│   └── diagnostic_redaction.rs
│
├── push/
│   ├── first_push.rs
│   ├── duplicate_push.rs
│   ├── conflicting_duplicate.rs
│   ├── interrupted_batch.rs
│   └── durable_acknowledgement.rs
│
├── pull/
│   ├── initial_pull.rs
│   ├── incremental_pull.rs
│   ├── continuation.rs
│   ├── invalid_cursor.rs
│   └── cross_book_cursor.rs
│
├── concurrency/
│   ├── independent_devices.rs
│   ├── simultaneous_pushes.rs
│   ├── concurrent_record_conflict.rs
│   ├── independent_books.rs
│   └── revocation_during_request.rs
│
├── streaming/
│   ├── bounded_memory.rs
│   ├── backpressure.rs
│   ├── interrupted_stream.rs
│   ├── resumable_stream.rs
│   └── cancellation.rs
│
├── documents/
│   ├── authorised_content.rs
│   ├── interrupted_upload.rs
│   ├── content_integrity.rs
│   └── cross_book_content.rs
│
├── financial/
│   ├── no_direct_posting.rs
│   ├── opaque_payload_boundary.rs
│   ├── exact_value_preservation.rs
│   ├── no_financial_last_write_wins.rs
│   └── acknowledgement_distinction.rs
│
├── distributed/
│   ├── multiple_instances.rs
│   ├── instance_restart.rs
│   ├── shared_durable_state.rs
│   ├── authority_fencing.rs
│   └── network_partition.rs
│
├── recovery/
│   ├── process_crash.rs
│   ├── lost_acknowledgement.rs
│   ├── database_outage.rs
│   ├── identity_outage.rs
│   ├── storage_exhaustion.rs
│   └── uncertain_outcome.rs
│
├── maintenance/
│   ├── graceful_shutdown.rs
│   ├── admission_draining.rs
│   ├── storage_cutover.rs
│   └── rolling_upgrade.rs
│
├── health/
│   ├── liveness.rs
│   ├── readiness.rs
│   ├── degraded_status.rs
│   └── protected_diagnostics.rs
│
└── architecture/
    ├── dependency_boundaries.rs
    ├── no_duplicate_ledger.rs
    ├── no_duplicate_runtime.rs
    ├── no_duplicate_database.rs
    ├── no_duplicate_offline_sync.rs
    └── no_duplicate_security.rs
```

Nested test files shall be connected to actual Cargo test targets.

### 131\. Existing test corrections

The existing process-level tests are valuable and shall be preserved.

The following corrections are mandatory.

| Existing test issue                                    | Required correction                                        |
| ------------------------------------------------------ | ---------------------------------------------------------- |
| Missing executable causes tests to return successfully | Fail mandatory verification when executable is unavailable |
| Two-device conflict scenario uses one device ID        | Register two independent devices                           |
| Requests are sent sequentially                         | Add genuine concurrent requests                            |
| Response-length calculation is unreliable              | Correct HTTP response framing                              |
| Blocking startup read may exceed deadline              | Use bounded process startup coordination                   |
| JSON extracted through string searching                | Use structured JSON parsing                                |
| Test environment may inherit deployment settings       | Isolate test configuration                                 |
| Temporary directories may remain                       | Use verified fixture lifecycle management                  |

Tests must demonstrate actual behaviour, not merely have names describing intended behaviour.

### 132\. Benchmarks

```text
benches/
├── server_startup.rs
├── surface_selection.rs
├── request_dispatch.rs
├── connection_overhead.rs
├── push_hosting.rs
├── pull_hosting.rs
├── streaming_throughput.rs
├── concurrent_devices.rs
├── concurrent_books.rs
├── memory_footprint.rs
├── reconnect_overhead.rs
├── large_content_transfer.rs
└── graceful_shutdown.rs
```

These benchmarks shall measure host-level overhead and end-to-end service behaviour.

Conflict algorithms, database internals and ledger algorithms shall be benchmarked in their respective authoritative crates.

### 133\. Verification fixtures

```text
fixtures/
├── configurations/
├── synthetic_users/
├── synthetic_books/
├── synthetic_devices/
├── encrypted_payloads/
├── duplicate_entries/
├── conflicting_entries/
├── malformed_requests/
├── protocol_versions/
├── interrupted_transfers/
├── content_manifests/
├── security_cases/
├── federation_cases/
└── expected_responses/
```

Fixtures shall not contain actual production credentials, Book keys or confidential financial records.

### 134\. Acceptance scenarios

| Scenario                                    | Required result                        |
| ------------------------------------------- | -------------------------------------- |
| Server starts with configured address       | Correct listener                       |
| Port zero requested                         | Actual bound port reported             |
| Required credential unavailable             | Safe startup refusal                   |
| Two independent installations               | Credentials appropriately isolated     |
| Direct journal endpoint requested           | Refused                                |
| Unapproved operation under /books           | Refused                                |
| Unsupported HTTP method                     | Refused                                |
| Forged user header                          | Refused or safely replaced             |
| Valid authorised device pushes              | Authoritative outcome returned         |
| Identical batch repeated                    | No duplicate accepted entries          |
| Duplicate ID with conflicting content       | Refused or reconciled                  |
| Two devices update conflicting records      | Authoritative conflict                 |
| Financial record disguised as a note        | Cannot bypass financial protection     |
| Connection drops after durable acceptance   | Safe retry                             |
| Device reconnects after prolonged absence   | Supported continuation                 |
| Device revoked during active session        | Authority revalidated                  |
| Book membership revoked                     | Subsequent unauthorised access refused |
| Cross-Book continuation attempted           | Refused                                |
| Large transfer                              | Bounded memory consumption             |
| Storage becomes unavailable                 | No false durable acknowledgement       |
| Server crashes                              | Recoverable authoritative state        |
| Identity service unavailable                | Protected operations fail safely       |
| Multiple server instances receive retries   | No duplicate authoritative state       |
| Network partition occurs                    | Authority rules preserved              |
| Server enters maintenance                   | Controlled admission                   |
| Store Move changes active storage           | Verified transition                    |
| Encrypted payload synchronised              | No false claim of ledger posting       |
| Exact monetary value transported            | Representation preserved               |
| Document content corrupted                  | Authoritative integrity failure        |
| Mandatory executable missing during testing | Release verification fails             |

### PART XIII — NORMATIVE INVARIANTS

### 135\. Sync Server invariants

| ID     | Binding requirement                                                       |
| ------ | ------------------------------------------------------------------------- |
| SS-001 | Authored Rust shall forbid unsafe code                                    |
| SS-002 | Existing package identity shall be preserved                              |
| SS-003 | Existing executable identity shall be preserved                           |
| SS-004 | No duplicate Ledger Core implementation                                   |
| SS-005 | No duplicate accounting implementation                                    |
| SS-006 | No duplicate Offline Sync engine                                          |
| SS-007 | No duplicate database engine                                              |
| SS-008 | No duplicate execution runtime                                            |
| SS-009 | No duplicate authentication engine                                        |
| SS-010 | No duplicate security policy engine                                       |
| SS-011 | No duplicate RBAC or ABAC engine                                          |
| SS-012 | No duplicate document repository                                          |
| SS-013 | No duplicate wire representation                                          |
| SS-014 | Only explicitly approved operations shall be exposed                      |
| SS-015 | Route permissions shall include applicable HTTP methods                   |
| SS-016 | Direct journal posting shall remain outside the sync surface              |
| SS-017 | Client-provided identity headers shall not establish trust                |
| SS-018 | Protected operations require authoritative identity                       |
| SS-019 | Protected operations require applicable authorisation                     |
| SS-020 | Device identifiers shall be validated                                     |
| SS-021 | Book scope shall be authoritative                                         |
| SS-022 | Organisation scope shall be authoritative                                 |
| SS-023 | Revoked authority shall not remain indefinitely valid                     |
| SS-024 | Signing secrets shall not be generated from system time                   |
| SS-025 | Credential persistence failures shall not be ignored                      |
| SS-026 | Independent installations shall have appropriately isolated credentials   |
| SS-027 | Credentials shall not appear in ordinary logs                             |
| SS-028 | Protected network operation requires appropriate transport security       |
| SS-029 | Opaque replication shall preserve applicable end-to-end encryption        |
| SS-030 | Book keys shall not be unnecessarily exposed                              |
| SS-031 | Durable acknowledgement requires authoritative durability evidence        |
| SS-032 | Lost responses shall not imply failed persistence                         |
| SS-033 | Duplicate delivery shall not duplicate accepted state                     |
| SS-034 | Conflicting duplicate content shall not be silently accepted              |
| SS-035 | Conflict handling shall remain authoritative in Offline Sync              |
| SS-036 | Client metadata shall not bypass financial classification                 |
| SS-037 | Committed financial history shall not be overwritten                      |
| SS-038 | Exact monetary representations shall be preserved                         |
| SS-039 | Opaque replication shall not be represented as verified financial posting |
| SS-040 | Continuation references shall remain scope-bound                          |
| SS-041 | Interrupted transfers shall have explicit recovery semantics              |
| SS-042 | Incomplete batches shall not report false completion                      |
| SS-043 | Streaming shall respect bounded resource policies                         |
| SS-044 | No arbitrary hardcoded business-volume ceilings                           |
| SS-045 | Physical resource exhaustion shall be handled explicitly                  |
| SS-046 | Durable replication state shall not depend exclusively on process memory  |
| SS-047 | Multiple server instances shall respect shared authority                  |
| SS-048 | Distributed authority conflicts shall be contained                        |
| SS-049 | Supported self-hosting shall not require central cloud services           |
| SS-050 | Unrelated Books shall be isolated where infrastructure permits            |
| SS-051 | Subscriptions shall not replace authoritative pull semantics              |
| SS-052 | Notifications shall not become financial authority                        |
| SS-053 | Health responses shall distinguish liveness and readiness                 |
| SS-054 | Shutdown shall preserve recoverable operation outcomes                    |
| SS-055 | Storage transitions shall integrate Store Move authority                  |
| SS-056 | Administrative operations shall require separate authorisation            |
| SS-057 | Existing client compatibility shall be explicitly managed                 |
| SS-058 | Mandatory verification shall not silently skip                            |
| SS-059 | Proposed capabilities shall not be represented as implemented             |
| SS-060 | Financial correctness and security shall take precedence over throughput  |

### PART XIV — EXISTING IMPLEMENTATION MIGRATION

### 136\. Existing file mapping

| Existing component      | Proposed destination                                             |
| ----------------------- | ---------------------------------------------------------------- |
| Cargo.toml              | Preserve package; reconcile dependencies                         |
| main()                  | main.rs and bootstrap/                                           |
| serve()                 | hosting/host.rs                                                  |
| Options                 | configuration/model.rs                                           |
| Options::from_args()    | cli/parser.rs                                                    |
| default_bind()          | configuration/network/listeners.rs                               |
| Options::store_file()   | storage_binding/                                                 |
| Options::secret()       | Replace through authoritative identity and security bindings     |
| surface_only()          | routing/middleware/surface_guard.rs                              |
| surface::SURFACE        | surface/manifest_binding.rs and compatibility                    |
| surface::serves()       | surface/allowed_operations.rs                                    |
| surface::outside()      | surface/refusal.rs                                               |
| api::router()           | Transitional application_binding/ and shared handler composition |
| api::governed()         | gateway_binding/governance_binding.rs                            |
| gateway::check          | Preserve authoritative gateway integration                       |
| Tokio bootstrap         | Transitional runtime_binding/bootstrap_binding.rs                |
| Existing unit tests     | Preserve and strengthen                                          |
| tests/sync_scenarios.rs | Preserve process-level scenarios                                 |

The existing `surface.rs` shall be reorganised without introducing a second competing surface implementation.

### 137\. Implementation sequence

| Phase | Required work                                                   |
| ----- | --------------------------------------------------------------- |
| 1     | Complete repository discovery and applicable ADR reconciliation |
| 2     | Identify actual API Server, gateway and Offline Sync consumers  |
| 3     | Execute existing tests                                          |
| 4     | Correct timestamp-derived signing secret                        |
| 5     | Correct credential path isolation                               |
| 6     | Correct ignored credential persistence errors                   |
| 7     | Establish typed configuration                                   |
| 8     | Preserve existing CLI and environment behaviour                 |
| 9     | Extract structured startup errors                               |
| 10    | Establish explicit lifecycle states                             |
| 11    | Strengthen readiness reporting                                  |
| 12    | Introduce exact operation and method surface selection          |
| 13    | Verify gateway middleware ordering                              |
| 14    | Verify identity header sanitisation                             |
| 15    | Integrate authoritative tenancy context                         |
| 16    | Strengthen device authority validation                          |
| 17    | Reconcile security and access-control interfaces                |
| 18    | Isolate shared handler composition                              |
| 19    | Reduce dependency on the complete API router                    |
| 20    | Reconcile authoritative backend selection                       |
| 21    | Introduce graceful shutdown                                     |
| 22    | Strengthen durable acknowledgement semantics                    |
| 23    | Correct existing process-level test harness                     |
| 24    | Add genuine multi-device concurrency tests                      |
| 25    | Integrate supported continuation contracts                      |
| 26    | Integrate bounded streaming                                     |
| 27    | Integrate resource admission and backpressure                   |
| 28    | Integrate supported content transfer                            |
| 29    | Integrate subscription hosting                                  |
| 30    | Integrate shared runtime when implemented                       |
| 31    | Integrate operational observability                             |
| 32    | Introduce protected maintenance controls                        |
| 33    | Integrate Store Move barriers                                   |
| 34    | Verify multiple-instance hosting                                |
| 35    | Integrate authoritative distributed fencing                     |
| 36    | Integrate supported federation contracts                        |
| 37    | Complete protocol compatibility verification                    |
| 38    | Complete security and financial boundary verification           |
| 39    | Complete scalability benchmarks                                 |
| 40    | Complete per-component design contracts                         |
| 41    | Validate machine-readable specifications                        |
| 42    | Conduct D4 design readiness assessment                          |

Implementation shall proceed dependency-first.

Unavailable authoritative interfaces shall be documented as blockers rather than replaced with fabricated implementations.

### PART XV — READINESS AND ACCEPTANCE

### 138\. D4 design readiness gates

### D4 design assessment

0/20

### 0%

Complete repository and ADR discovery

Existing application files fully mapped

API Server dependency reconciled

Offline Sync contracts reconciled

Shared runtime boundary reconciled

Database backend policy reconciled

Ledger and accounting boundaries established

Security and identity interfaces reconciled

Exact route and method surface specified

Device and tenant authority specified

Acknowledgement and continuation semantics specified

Streaming and resource contracts specified

Encryption and credential protection specified

Distributed and federation boundaries reconciled

Recovery and shutdown contracts specified

Store Move coordination specified

Protocol compatibility established

Machine-readable specifications validated

Per-component documentation completed

Acceptance tests traceable to requirements

Manual verification checklist. Checking an item does not independently certify readiness.

### 139\. Production acceptance

| Area                | Required evidence                                    |
| ------------------- | ---------------------------------------------------- |
| Build               | Supported builds succeed                             |
| Safety              | Safe Rust requirements satisfied                     |
| Authentication      | Authoritative identity enforcement verified          |
| Authorisation       | Operation and scope enforcement verified             |
| Surface             | Unapproved routes cannot execute                     |
| Credentials         | Secure provisioning and isolation verified           |
| Transport           | Appropriate network protection verified              |
| Synchronisation     | Push, pull and resume behaviour verified             |
| Idempotency         | Repeated delivery remains safe                       |
| Concurrency         | Actual simultaneous device operations verified       |
| Durability          | Acknowledged information survives supported failures |
| Financial integrity | No bypass of authoritative financial rules           |
| Streaming           | Bounded resource consumption verified                |
| Isolation           | Cross-Book and cross-tenant access prevented         |
| Recovery            | Interrupted operations safely recoverable            |
| Deployment          | Supported self-hosted configurations verified        |
| Distributed hosting | Shared authority preserved                           |
| Compatibility       | Supported clients remain interoperable               |
| Observability       | Useful protected operational evidence                |
| Testing             | Mandatory tests executed and passed                  |

### 140\. Architectural freeze criteria

The application shall not be architecturally frozen until:

* Every critical responsibility has an authoritative owner.

* Existing interfaces have a documented compatibility path.

* Security weaknesses identified in the current implementation have an accepted correction.

* Offline Sync and runtime dependencies are reconciled.

* Financial replication and financial execution remain distinct.

* No critical unresolved trust-boundary contradictions remain.

* Required design contracts and verification criteria are complete.

D4 design readiness is not equivalent to production implementation readiness.

### PART XVI — FINAL VIMBAI ARCHITECTURE

### 141\. Application separation

```text
rust/
├── crates/
│   ├── common/
│   ├── runtime/
│   ├── application/
│   │   └── automation-hands/
│   │
│   ├── kernel/
│   │   ├── ledger-core/
│   │   └── ledger-services/
│   │
│   ├── domains/
│   │
│   ├── platform/
│   │   ├── offline-sync/
│   │   ├── identity/
│   │   ├── tenancy/
│   │   ├── access-control/
│   │   ├── documents/
│   │   └── ...
│   │
│   └── adapters/
│       ├── database/
│       ├── gateway/
│       └── wire/
│
└── apps/
    ├── api-server/
    ├── local-runtime/
    ├── worker/
    ├── sync-server/
    └── store-move/
```

| Application   | Primary responsibility                   |
| ------------- | ---------------------------------------- |
| API Server    | General connected application hosting    |
| Local Runtime | Independent local application hosting    |
| Worker        | Background workload hosting              |
| Store Move    | Storage migration and controlled cutover |
| Sync Server   | Dedicated synchronisation hosting        |

All applications shall reuse authoritative Vimbai components rather than maintain separate financial systems.

### 142\. Expected final capabilities

Reliable synchronisation

Safe repeated delivery, incremental exchange and resumable operations.

Financial protection

Synchronisation cannot bypass authoritative ledger rules.

Privacy

Protected transport, encrypted replication and scoped authority.

Offline independence

Devices can operate locally and reconnect when connectivity permits.

Independent hosting

Self-hosted and independently scalable synchronisation infrastructure.

Federation

Authorised exchange between independently governed installations.

Resilience

Recoverable failures, controlled shutdown and resource-aware hosting.

Architectural consistency

No competing ledger, database, runtime or synchronisation engine.

### 143\. Repository evidence and completion status

The design is grounded in the following repository resources at commit `66a98f8e175b74bfb85ef2516a6d3fd23e5531b1`.

| Repository resource      | Inspection status               |
| ------------------------ | ------------------------------- |
| Sync Server directory    | Complete recursive listing      |
| Cargo.toml               | Completely read                 |
| src/main.rs              | Completely read                 |
| src/surface.rs           | Completely read                 |
| tests/sync_scenarios.rs  | Completely read                 |
| Offline Sync directory   | Complete recursive listing      |
| Offline Sync lib.rs      | Completely read                 |
| Offline Sync sync.rs     | Partially read                  |
| Offline Sync conflict.rs | Partially read                  |
| OFFLINE-SYNC-DESIGN.md   | Introductory sections inspected |
| Shared runtime directory | Verified design-only structure  |

### Design completion summary

Existing application files inspected

### 4/4

Design sections

### 143

Normative invariants

### 60

Implementation phases

### 42

Acceptance scenarios

### 30

D4 certificationPending

Outstanding work and limitations: All four existing Sync Server files were completely inspected. Supporting Offline Sync source and design documents were partially inspected. Complete repository-wide discovery, applicable ADR reconciliation, API Server handler inspection, gateway middleware verification, open pull requests and all supporting component contracts remain outstanding.

The expanded directory structure, streaming interfaces, federation hosting, distributed deployment coordination and shared runtime integration are proposed architectural decisions. The individual supporting documents have been specified but not separately authored. No repository files have been modified, and no tests have been executed.

The highest-priority implementation correction is the insecure fallback JWT secret generation.

The final architectural separation must remain:

`apps/sync-server/` hosts synchronisation. `platform/offline-sync/` governs synchronisation. `crates/platform/runtime/` governs execution. `adapters/database/` governs persistence. `kernel/ledger-core/` governs financial recording and integrity.

No application shall undermine that separation.

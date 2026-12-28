Worked for 4m 35s

### VIMBAI LOCAL RUNTIME

### Comprehensive system design and implementation specification

| Property                     | Specification                                         |
| ---------------------------- | ----------------------------------------------------- |
| Repository                   | Benwellonedge28/Vimbai                                |
| Crate directory              | rust/apps/local-runtime/                              |
| Existing package             | vimbai_local                                          |
| Existing executable          | vimbai-local                                          |
| Architectural classification | Application executable and on-device composition root |
| Proposed master document     | LOCAL-RUNTIME-DESIGN.md                               |
| Proposed normative contract  | LOCAL-RUNTIME-CONTRACT.md                             |
| Target design readiness      | D4                                                    |
| Implementation approach      | Expand and strengthen the existing application        |
| Safety                       | Safe Rust                                             |
| Operating model              | Offline-first, local-first, sovereign                 |
| Repository baseline          | 0f033a6eac9284fe9728f39770ddc2a5fddc7828              |

### 1\. Repository inspection

I inspected the actual repository through the Repository Manager, including the complete existing `main.rs`, the crate manifest and the recursive directory listing.

The existing application has the following structure:

```text
rust/apps/local-runtime/
├── Cargo.toml
├── src/
│   └── main.rs
└── tests/
    └── offline.rs
```

| Existing file    | Size         |
| ---------------- | ------------ |
| Cargo.toml       | 755 bytes    |
| src/main.rs      | 9,479 bytes  |
| tests/offline.rs | 21,779 bytes |

The existing implementation is already an on-device application that hosts Vimbai's engine within one process, rather than requiring a separate remote server.

Its architectural intention is correct: an offline Vimbai installation must use the same financial and application rules as a connected Vimbai installation.

### 1.1 Existing capabilities verified in the source

| Capability                      | Existing implementation   |
| ------------------------------- | ------------------------- |
| Safe Rust                       | #![forbid(unsafe_code)]   |
| Local HTTP server               | Axum                      |
| Asynchronous execution          | Tokio                     |
| Application engine              | api::router()             |
| Gateway enforcement             | Shared vimbai_gateway     |
| Local persistence configuration | store.db                  |
| Runtime profiles                | core and full             |
| Default network binding         | 127.0.0.1:8000            |
| Dynamic port allocation         | Supported through port 0  |
| Persistent signing secret       | jwt_secret file           |
| Data directory configuration    | CLI and environment       |
| Service discovery               | Gateway address manifest  |
| Unavailable service handling    | Refusal through gateway   |
| Request governance              | api::governed()           |
| Offline tests                   | Existing tests/offline.rs |

The existing core profile explicitly includes:

```text
accounting
departmental-accounting
audit-compliance
book-sync
```

Authentication remains available independently of these profile members.

The full profile exposes the routes present in the shared gateway manifest.

### 1.2 Existing dependencies

The actual `Cargo.toml` declares:

```text
vimbai_local
├── vimbai_api          (aliased as api)
├── vimbai_gateway
├── vimbai_sso          (aliased as sso)
├── axum
├── tokio
├── tower
├── chrono
└── serde_json
```

This is important because the local application already reuses the API engine and gateway rather than implementing separate financial handlers.

That reuse must be preserved while improving the separation between application composition and reusable runtime infrastructure.

### 2\. Relationship with the existing design documents

The repository now contains both of the following design documents:

| Design document                           | Repository size | Responsibility                              |
| ----------------------------------------- | --------------- | ------------------------------------------- |
| rust/crates/platform/runtime/RUNTIME-DESIGN.md     | 81,098 bytes    | Universal reusable execution infrastructure |
| rust/apps/api-server/API-SERVER-DESIGN.md | 157,212 bytes   | API hosting and request execution boundary  |

The `rust/crates/platform/runtime/` directory currently contains its design document but no Rust implementation at the inspected commit.

Therefore, the local-runtime application must become a consumer of the proposed shared runtime crate as it is implemented.

It must not become another universal execution engine.

The distinction shall be:

* `crates/platform/runtime/` determines how Vimbai executes work.

* `apps/api-server/` determines how Vimbai exposes application operations through its API.

* `apps/local-runtime/` determines how Vimbai is installed, assembled, started, operated and recovered on a local device.

This distinction is fundamental to avoiding architectural duplication.

### 3\. Existing implementation findings

The following findings come from the actual local-runtime source and the inspected portion of its offline tests.

| Finding                                                        | Required improvement                                                                    |
| -------------------------------------------------------------- | --------------------------------------------------------------------------------------- |
| Entire application resides in main.rs                          | Decompose into local application responsibilities                                       |
| Four core service names are compiled into a constant           | Use validated, versioned deployment profile definitions                                 |
| Unknown profile names effectively receive core mounts          | Explicitly validate and reject unknown profiles                                         |
| Configuration is passed through process environment mutations  | Introduce typed configuration and explicit dependency construction                      |
| Signing secret generated using /dev/urandom                    | Delegate portable cryptographic randomness to the authoritative security infrastructure |
| Secret file written before restrictive permissions are applied | Use secure creation and atomic persistence                                              |
| Secret permission-setting failures are ignored                 | Fail securely when protection cannot be established                                     |
| Existing secret read failures can lead to secret regeneration  | Distinguish missing, inaccessible and corrupt secrets                                   |
| Startup failures frequently panic                              | Introduce structured startup failures and actionable diagnostics                        |
| Listening announcement precedes engine construction            | Distinguish socket binding from actual application readiness                            |
| Local data directory falls back to .vimbai                     | Introduce explicit platform-aware directory resolution                                  |
| No explicit graceful shutdown in main.rs                       | Bind shared runtime shutdown to local application lifecycle                             |
| Backup comment suggests copying the directory                  | Require database-consistent backup and restoration                                      |
| Offline tests can pass when the executable is missing          | Make release verification fail when required tests cannot execute                       |
| Explicit non-loopback binding is accepted                      | Require validated remote-access configuration and security enforcement                  |

These findings do not mean the existing application is entirely defective. They identify the areas that need strengthening for production-grade local deployment.

### PART I — PURPOSE AND ARCHITECTURAL BOUNDARIES

### 4\. Purpose

The local-runtime application shall provide a complete, independently operable Vimbai installation on a supported device without requiring a permanent internet connection, remote application server or managed cloud infrastructure.

A user shall be able to install Vimbai, create or open a Book, authenticate, record transactions, manage documents, perform authorised operations, generate financial statements, back up information and recover the installation locally.

The application shall support deployment on:

| Environment                | Intended capability                                                    |
| -------------------------- | ---------------------------------------------------------------------- |
| Android devices            | Embedded or locally hosted execution, subject to platform restrictions |
| iOS devices                | Embedded execution, subject to platform restrictions                   |
| Windows                    | Desktop and local service                                              |
| Linux                      | Desktop, local service and edge server                                 |
| macOS                      | Desktop and local service                                              |
| Single-board computers     | Resource-aware local deployment                                        |
| Home servers               | Independent household infrastructure                                   |
| Business computers         | Local business operations                                              |
| Branch servers             | Multi-user local operations                                            |
| Institutional edge servers | Locally autonomous organisational operations                           |
| Disconnected environments  | Extended offline operation                                             |
| Air-gapped environments    | Controlled, explicitly offline operation                               |

These are target deployment environments, not claims of current platform support.

### 5\. Fundamental objectives

The application shall provide:

* Complete local operation.

* Financial correctness identical to connected Vimbai.

* Independence from mandatory cloud infrastructure.

* Secure local authentication.

* Persistent local Books.

* Configurable deployment capabilities.

* Local application lifecycle management.

* Portable installation.

* Low-resource operation.

* Battery-aware operation.

* Controlled local networking.

* Optional synchronisation.

* Optional federation connectivity.

* Secure backup and restoration.

* Crash recovery.

* Safe upgrades.

* Long-term data accessibility.

* Local document processing.

* Continuous financial reporting.

* Device-level privacy.

* Multi-Book operation.

* Organisational isolation.

* Accessible local administration.

* Verifiable operational readiness.

* Graceful degradation.

### 6\. Non-duplication contract

| Authoritative component           | Responsibility that local-runtime must not duplicate                                                     |
| --------------------------------- | -------------------------------------------------------------------------------------------------------- |
| crates/platform/runtime/                   | Execution, scheduling, concurrency, parallelism, resource governance, supervision, distributed execution |
| apps/api-server/                  | HTTP handlers, API contracts, request parsing, API response construction                                 |
| adapters/gateway/                 | Gateway routing and request admission enforcement                                                        |
| adapters/database/                | SQLite/PostgreSQL persistence, transactions, database migrations and physical recovery                   |
| adapters/wire/                    | Canonical wire serialization                                                                             |
| kernel/ledger-core/               | Double-entry invariants, journal integrity, posting authority, reversals                                 |
| kernel/ledger-services/           | Ledger operations and ledger-facing financial views                                                      |
| domains/accounting/               | Accounting treatment, recognition and accounting principles                                              |
| application/                      | Cross-domain business operation orchestration                                                            |
| common/                           | Money, identifiers, dates, currencies and shared primitives                                              |
| domains/security/                 | Security policies, decisions, obligations and security evidence                                          |
| platform/identity/                | Authentication, credentials, sessions and identity verification                                          |
| platform/access-control/rbac/     | Role-based access decisions                                                                              |
| platform/access-control/abac/     | Attribute-based access decisions                                                                         |
| platform/tenancy/                 | Organisation and Book ownership and access scope                                                         |
| platform/books/                   | Book lifecycle, Book containers and Book configuration, where implemented                                |
| platform/offline-sync/            | Synchronisation protocols, conflict resolution and replication                                           |
| platform/documents/               | Document lifecycle, content, templates, evidence and retention                                           |
| domains/multimodal/               | OCR+, image, audio and document extraction                                                               |
| platform/events/                  | Event publication and delivery                                                                           |
| platform/cache/                   | Cache semantics and invalidation                                                                         |
| platform/notifications/           | Notification management                                                                                  |
| platform/alerts/                  | Alert management                                                                                         |
| platform/integrations/            | External provider communication                                                                          |
| platform/webhooks/                | Webhook lifecycle and delivery                                                                           |
| platform/admin/                   | Platform administration operations                                                                       |
| domains/automation/               | Automation rules and business triggers                                                                   |
| application/automation-hands/     | Execution of authorised automation actions                                                               |
| apps/worker/                      | Dedicated background worker deployment                                                                   |
| apps/sync-server/                 | Synchronisation server deployment                                                                        |
| apps/store-move/                  | Database migration utility                                                                               |
| Financial and operational domains | Their respective business rules                                                                          |

The local-runtime may configure, construct, invoke and supervise the integration of these components through their published interfaces.

It shall never reproduce their internal algorithms.

### 7\. Architectural position

Vimbai clients

Mobile · Desktop · Browser · Local network clients

apps/local-runtime

Installation · Bootstrap · Device configuration · Local hosting · Lifecycle

apps/api-server

Shared API engine

crates/platform/runtime

Shared execution infrastructure

Application orchestration

Authorised operations and cross-domain coordination

Financial domains

Operational domains

Platform services

Security and identity

Ledger core and services

Database and wire adapters

Local persistent storage

SQLite · Book data · Protected content · Recovery material

The diagram represents logical composition, not permission for unrestricted dependencies between crates.

### 8\. Dependency direction

The intended dependency direction is:

```text
apps/local-runtime
    ├── crates/platform/runtime
    ├── apps/api-server (reusable library interface)
    ├── adapters/gateway
    └── published component construction interfaces
```

The following dependencies shall be prohibited:

```text
crates/platform/runtime ────────────> apps/local-runtime
kernel/ledger-core ────────> apps/local-runtime
domains/* ─────────────────> apps/local-runtime
platform/* ────────────────> apps/local-runtime
adapters/database ─────────> apps/local-runtime
apps/api-server ───────────> apps/local-runtime
```

The reusable runtime shall remain usable without the local executable.

### PART II — COMPREHENSIVE DIRECTORY STRUCTURE

### 9\. Root directory

The following is the proposed target structure, expanding the existing application rather than creating a separate V2.

```text
rust/apps/local-runtime/
├── AGENTS.md
├── Cargo.toml
├── README.md
├── CHANGELOG.md
├── LOCAL-RUNTIME-DESIGN.md
├── LOCAL-RUNTIME-CONTRACT.md
│
├── src/
├── contracts/
├── specifications/
├── configuration/
├── profiles/
├── packaging/
├── deployment/
├── fixtures/
├── tests/
├── benches/
├── examples/
└── docs/
```

The package name `vimbai_local` and executable name `vimbai-local` shall be preserved.

### 10\. Complete source architecture

```text
src/
├── main.rs
├── lib.rs
│
├── foundation/
├── cli/
├── configuration/
├── bootstrap/
├── composition/
├── installation/
├── environment/
├── device/
├── profiles/
├── capabilities/
├── directories/
├── instance/
├── hosting/
├── networking/
├── lifecycle/
├── first_run/
├── local_access/
├── identity_binding/
├── security_binding/
├── tenancy_binding/
├── book_binding/
├── storage_binding/
├── runtime_binding/
├── api_binding/
├── gateway_binding/
├── application_binding/
├── offline_operation/
├── synchronisation_binding/
├── federation_binding/
├── worker_binding/
├── automation_binding/
├── documents_binding/
├── multimodal_binding/
├── integration_binding/
├── events_binding/
├── notifications_binding/
├── administration/
├── backup_binding/
├── restoration_binding/
├── recovery/
├── upgrades/
├── portability/
├── power/
├── resource_binding/
├── privacy/
├── observability/
├── health/
├── diagnostics/
├── platform/
├── compatibility/
└── errors/
```

These directories represent local application responsibilities and integration boundaries.

A binding directory shall contain only the code necessary to connect an authoritative component to the local installation. Where a published component interface already provides everything needed, the binding should remain small or be consolidated rather than introducing unnecessary wrappers.

### 11\. Foundation

```text
src/foundation/
├── mod.rs
├── application_identity.rs
├── application_version.rs
├── installation_identity.rs
├── instance_identity.rs
├── build_information.rs
├── startup_context.rs
├── local_context.rs
└── compatibility_information.rs
```

Responsibilities:

* Identify the local application installation.

* Expose executable and build versions.

* Establish local startup context.

* Distinguish an installation from a running process.

* Bind shared identifier types.

* Provide compatibility information.

No duplicate identifier generation framework shall be introduced.

### 12\. Executable entry point

```text
src/
├── main.rs
└── lib.rs
```

`main.rs` shall become a minimal executable entry point responsible for:

* Reading startup arguments.

* Invoking the application bootstrap.

* Returning an appropriate exit status.

`lib.rs` shall expose testable local application construction and lifecycle interfaces.

It shall not become a second reusable runtime crate.

### 13\. Command-line interface

```text
src/cli/
├── mod.rs
├── arguments.rs
├── parser.rs
├── validation.rs
├── help.rs
├── output.rs
├── exit_status.rs
│
└── commands/
    ├── mod.rs
    ├── start.rs
    ├── stop.rs
    ├── status.rs
    ├── initialise.rs
    ├── configuration.rs
    ├── profiles.rs
    ├── capabilities.rs
    ├── backup.rs
    ├── restore.rs
    ├── recover.rs
    ├── verify.rs
    ├── diagnostics.rs
    ├── upgrade.rs
    └── version.rs
```

Existing commands shall remain compatible:

```bash
vimbai-local
vimbai-local --profile full
vimbai-local --port 9000
vimbai-local --data-dir /path/to/data
vimbai-local --help
```

Proposed additional administrative commands include:

```bash
vimbai-local status
vimbai-local verify
vimbai-local diagnostics
vimbai-local profiles list
vimbai-local backup
vimbai-local restore
vimbai-local recover
```

The commands shall delegate to authoritative services. For example, the backup command shall not implement its own database snapshot algorithm.

### 14\. Configuration

```text
src/configuration/
├── mod.rs
├── model.rs
├── defaults.rs
├── loader.rs
├── precedence.rs
├── validation.rs
├── effective.rs
├── migration.rs
├── redaction.rs
│
├── sources/
│   ├── mod.rs
│   ├── arguments.rs
│   ├── environment.rs
│   ├── configuration_file.rs
│   └── platform_settings.rs
│
└── sections/
    ├── mod.rs
    ├── installation.rs
    ├── hosting.rs
    ├── storage.rs
    ├── runtime.rs
    ├── security.rs
    ├── profiles.rs
    ├── networking.rs
    ├── synchronisation.rs
    ├── backup.rs
    ├── power.rs
    └── observability.rs
```

Configuration precedence shall be explicitly documented and validated.

Proposed precedence, from lowest to highest:

* Built-in safe defaults.

* Installation configuration.

* Authorised platform configuration.

* Environment overrides.

* Explicit command-line overrides.

Security policy restrictions shall remain binding regardless of configuration precedence.

An example proposed configuration:

```toml
[installation]
profile = "core"

[hosting]
bind = "127.0.0.1:8000"

[storage]
data_directory = "./vimbai-data"

[networking]
remote_access = false

[synchronisation]
enabled = false

[runtime]
resource_policy = "adaptive"

[backup]
destination = "./backups"
```

The final configuration schema must reference the shared runtime, database, identity and security schemas rather than redefine them.

### 15\. Bootstrap

```text
src/bootstrap/
├── mod.rs
├── initialise.rs
├── startup_plan.rs
├── prerequisites.rs
├── validation.rs
├── dependency_order.rs
├── startup_report.rs
│
├── stages/
│   ├── mod.rs
│   ├── configuration.rs
│   ├── environment.rs
│   ├── installation.rs
│   ├── instance.rs
│   ├── security.rs
│   ├── storage.rs
│   ├── recovery.rs
│   ├── runtime.rs
│   ├── application.rs
│   ├── gateway.rs
│   ├── hosting.rs
│   └── readiness.rs
│
└── failure/
    ├── mod.rs
    ├── cleanup.rs
    ├── startup_abort.rs
    └── safe_state.rs
```

Bootstrap shall coordinate local startup order. It shall not implement the shared runtime's general dependency graph or execution scheduler.

### 16\. Composition root

```text
src/composition/
├── mod.rs
├── application.rs
├── dependencies.rs
├── service_bindings.rs
├── component_configuration.rs
├── capability_resolution.rs
├── validation.rs
└── assembled_application.rs
```

The composition root shall construct the local application using explicit component dependencies.

The current mechanism of setting environment variables before calling `api::router()` shall gradually migrate toward typed configuration and explicit construction interfaces.

Existing environment-based compatibility shall be maintained during migration.

### 17\. Installation management

```text
src/installation/
├── mod.rs
├── installation_manifest.rs
├── initialise.rs
├── discovery.rs
├── validation.rs
├── installation_state.rs
├── permissions.rs
├── ownership.rs
├── version.rs
├── repair.rs
└── uninstall_preparation.rs
```

Installation management shall distinguish:

* New installations.

* Existing installations.

* Incomplete installations.

* Installations requiring migration.

* Installations requiring recovery.

* Incompatible installations.

Uninstalling the application shall not automatically destroy the user's financial information.

### 18\. Environment

```text
src/environment/
├── mod.rs
├── operating_system.rs
├── architecture.rs
├── process_environment.rs
├── filesystem_environment.rs
├── platform_capabilities.rs
├── execution_environment.rs
├── connectivity_environment.rs
└── validation.rs
```

This subsystem identifies the environment in which the application is running.

Hardware scheduling, resource optimisation and general-purpose capability discovery remain owned by the shared runtime wherever its published interfaces provide them.

### 19\. Device integration

```text
src/device/
├── mod.rs
├── device_context.rs
├── device_registration.rs
├── device_identity_binding.rs
├── device_capabilities.rs
├── device_change.rs
├── device_replacement.rs
├── device_revocation_binding.rs
└── device_migration.rs
```

A device shall not be considered authorised merely because Vimbai is installed on it.

Device registration and revocation must use the authoritative identity and security components.

### 20\. Deployment profiles

```text
src/profiles/
├── mod.rs
├── profile_reference.rs
├── loader.rs
├── resolver.rs
├── validation.rs
├── dependency_validation.rs
├── activation.rs
├── transition.rs
└── effective_profile.rs
```

Profiles determine which installed services are exposed and enabled.

The existing `core` and `full` profiles shall be retained.

Additional technical deployment profiles may be provided as configuration data:

| Profile    | Purpose                                             |
| ---------- | --------------------------------------------------- |
| core       | Existing core bookkeeping capabilities              |
| full       | All supported and authorised installed capabilities |
| minimal    | Resource-constrained installation                   |
| air-gapped | Explicitly disconnected operation                   |
| edge       | Local organisational deployment                     |
| custom     | User-configured service selection                   |

These are technical deployment profiles, not hardcoded business industries or Book types.

A profile cannot override authorisation, subscription entitlement, security policy or service dependencies.

### 21\. Capability management

```text
src/capabilities/
├── mod.rs
├── manifest_binding.rs
├── installed.rs
├── enabled.rs
├── available.rs
├── unavailable.rs
├── dependency_resolution.rs
├── activation.rs
├── deactivation.rs
└── reporting.rs
```

Capabilities shall distinguish:

* Compiled into the application.

* Installed.

* Enabled by deployment configuration.

* Available under current operating conditions.

* Authorised for the current user.

* Entitled for the applicable Book.

* Temporarily unavailable.

* Unsupported on the current platform.

Adding a new domain crate shall not require rewriting the local-runtime application.

Service registration shall use the shared authoritative service catalogue.

### 22\. Directory management

```text
src/directories/
├── mod.rs
├── layout.rs
├── resolution.rs
├── creation.rs
├── permissions.rs
├── canonicalisation.rs
├── validation.rs
│
├── locations/
│   ├── mod.rs
│   ├── configuration.rs
│   ├── data.rs
│   ├── protected_data.rs
│   ├── cache.rs
│   ├── temporary.rs
│   ├── logs.rs
│   ├── backups.rs
│   └── recovery.rs
│
└── migration/
    ├── mod.rs
    ├── legacy_layout.rs
    ├── relocation.rs
    └── verification.rs
```

The application shall resolve platform-appropriate directories, prevent unsafe path traversal, detect inappropriate permissions and coordinate directory relocation.

It must preserve existing installations using `store.db` and `jwt_secret` during migration.

### 23\. Local instance management

```text
src/instance/
├── mod.rs
├── instance_descriptor.rs
├── instance_lock.rs
├── ownership.rs
├── discovery.rs
├── endpoint_descriptor.rs
├── process_identity.rs
├── stale_instance.rs
├── multiple_instances.rs
└── cleanup.rs
```

This subsystem prevents accidental simultaneous application ownership of an incompatible local data directory.

It does not replace database locking, transaction isolation or distributed fencing.

Multiple installations may run independently using distinct authorised data directories and endpoints.

### 24\. Local hosting

```text
src/hosting/
├── mod.rs
├── host.rs
├── host_configuration.rs
├── listener.rs
├── endpoint.rs
├── bound_address.rs
├── startup.rs
├── serving.rs
├── shutdown.rs
│
└── transports/
    ├── mod.rs
    ├── loopback.rs
    ├── local_socket.rs
    ├── embedded.rs
    └── local_network.rs
```

The hosting subsystem shall expose the existing API engine through the selected local transport.

It shall not create alternative accounting endpoints or a separate request-processing implementation.

Embedded and local-socket transports are proposed extensions, subject to platform and API compatibility.

### 25\. Networking

```text
src/networking/
├── mod.rs
├── configuration.rs
├── binding.rs
├── loopback_policy.rs
├── local_network_access.rs
├── connectivity_state.rs
├── interface_change.rs
├── outbound_policy_binding.rs
│
├── remote_access/
│   ├── mod.rs
│   ├── activation.rs
│   ├── authorisation_binding.rs
│   ├── transport_security_binding.rs
│   └── deactivation.rs
│
└── discovery/
    ├── mod.rs
    ├── endpoint_advertisement.rs
    └── visibility.rs
```

Loopback shall remain the default.

Remote access must require explicit activation, authentication, transport protection and authoritative security approval.

A device shall never expose its Books to the local network simply because it has joined Wi-Fi.

### 26\. Application lifecycle

```text
src/lifecycle/
├── mod.rs
├── state.rs
├── controller.rs
├── start.rs
├── ready.rs
├── pause.rs
├── resume.rs
├── suspend.rs
├── shutdown.rs
├── restart.rs
├── termination.rs
│
└── platform_events/
    ├── mod.rs
    ├── foreground.rs
    ├── background.rs
    ├── sleep.rs
    ├── wake.rs
    └── system_shutdown.rs
```

The local application lifecycle shall be distinct from the shared runtime's task lifecycle.

It shall translate operating-system events into authorised shared runtime operations.

### 27\. First-run experience

```text
src/first_run/
├── mod.rs
├── state.rs
├── installation_check.rs
├── security_initialisation.rs
├── owner_setup_binding.rs
├── storage_initialisation.rs
├── book_setup_binding.rs
├── import_existing_binding.rs
├── recovery_option.rs
└── completion.rs
```

First-run orchestration shall allow the user to:

* Initialise a new installation.

* Restore an existing installation.

* Import an authorised Book.

* Establish local authentication.

* Select local storage and backup preferences.

Account creation, Book creation and financial defaults remain owned by the respective components.

### 28\. Local access

```text
src/local_access/
├── mod.rs
├── access_context.rs
├── client_connection.rs
├── trusted_transport.rs
├── local_session_binding.rs
├── screen_lock_binding.rs
├── inactivity_binding.rs
├── session_resume.rs
└── access_revocation.rs
```

Being physically present at the device shall not automatically grant access to all Books.

Loopback access is a transport property, not proof of identity.

### 29\. Identity binding

```text
src/identity_binding/
├── mod.rs
├── provider_configuration.rs
├── local_identity_provider.rs
├── credential_storage_binding.rs
├── session_binding.rs
├── offline_authentication.rs
├── authentication_recovery.rs
├── device_authentication.rs
├── key_reference.rs
└── compatibility.rs
```

The existing `vimbai_sso` integration shall be preserved and strengthened.

The local application must not implement password hashing, token signing, MFA algorithms or a second identity database.

### 30\. Security binding

```text
src/security_binding/
├── mod.rs
├── security_configuration.rs
├── context_binding.rs
├── policy_binding.rs
├── enforcement_binding.rs
├── obligations_binding.rs
├── local_trust_boundary.rs
│
├── keys/
│   ├── mod.rs
│   ├── provider_binding.rs
│   ├── protected_storage.rs
│   ├── signing_key_reference.rs
│   ├── key_rotation_binding.rs
│   └── key_recovery_binding.rs
│
├── protection/
│   ├── mod.rs
│   ├── filesystem_protection.rs
│   ├── process_protection.rs
│   ├── transport_protection.rs
│   └── temporary_data_protection.rs
│
└── incidents/
    ├── mod.rs
    ├── quarantine_binding.rs
    ├── incident_reporting.rs
    └── recovery_binding.rs
```

The current `secret_in()` and `random_secret()` mechanisms shall migrate to authoritative, portable key-management interfaces.

The local application shall not become a cryptographic library.

### 31\. Tenancy binding

```text
src/tenancy_binding/
├── mod.rs
├── context.rs
├── organisation_scope.rs
├── book_scope.rs
├── membership_binding.rs
├── scope_validation.rs
└── isolation_verification.rs
```

Local deployment shall preserve the same organisation and Book ownership rules as connected deployment.

The installation owner, device owner, organisation owner and Book owner are distinct concepts.

### 32\. Book binding

```text
src/book_binding/
├── mod.rs
├── book_service.rs
├── local_book_discovery.rs
├── book_opening.rs
├── book_closing.rs
├── book_activation.rs
├── book_availability.rs
├── book_import.rs
├── book_export.rs
├── book_recovery.rs
└── container_binding.rs
```

Book creation, configuration, lifecycle, portable containers and ownership remain within the authoritative Book infrastructure.

The local application coordinates their availability on the device.

### 33\. Storage binding

```text
src/storage_binding/
├── mod.rs
├── store_configuration.rs
├── store_selection.rs
├── store_opening.rs
├── store_initialisation.rs
├── store_health.rs
├── store_shutdown.rs
│
├── sqlite/
│   ├── mod.rs
│   ├── local_configuration.rs
│   ├── file_location.rs
│   └── capability_binding.rs
│
├── content/
│   ├── mod.rs
│   ├── content_location.rs
│   └── content_provider_binding.rs
│
└── migration/
    ├── mod.rs
    ├── schema_binding.rs
    ├── legacy_store_binding.rs
    └── migration_status.rs
```

SQLite shall remain the primary local persistence backend under the established database architecture.

No SQL engine, schema migration engine or transaction implementation shall be duplicated here.

### 34\. Shared runtime binding

```text
src/runtime_binding/
├── mod.rs
├── configuration.rs
├── construction.rs
├── runtime_handle.rs
├── startup.rs
├── shutdown.rs
├── suspension.rs
├── resumption.rs
├── workload_registration.rs
├── resource_policy_binding.rs
├── supervision_binding.rs
└── health_binding.rs
```

This is the primary integration boundary with `crates/platform/runtime/`.

The following shall not exist as independent execution subsystems inside local-runtime:

```text
scheduler/
executor/
thread_pool/
parallel_engine/
distributed_scheduler/
consensus/
load_balancer/
resource_manager/
task_supervisor/
retry_engine/
```

Their authoritative implementations belong to the shared runtime or another designated component.

### 35\. API binding

```text
src/api_binding/
├── mod.rs
├── api_configuration.rs
├── engine_construction.rs
├── router_binding.rs
├── request_context_binding.rs
├── local_transport_binding.rs
├── service_availability.rs
└── compatibility.rs
```

The current `api::router()` and `api::governed()` integration shall migrate through this boundary.

The local application must reuse the same API request contracts and business operations as the server application.

### 36\. Gateway binding

```text
src/gateway_binding/
├── mod.rs
├── gateway_configuration.rs
├── manifest_binding.rs
├── served_mounts.rs
├── unserved_mounts.rs
├── gateway_construction.rs
├── middleware_binding.rs
└── trust_boundary.rs
```

The existing `engine_with_gateway()` function shall migrate here.

Gateway checks must remain implemented by `vimbai_gateway`.

### 37\. Application orchestration binding

```text
src/application_binding/
├── mod.rs
├── service_context.rs
├── service_registration.rs
├── operation_dispatch_binding.rs
├── local_dependencies.rs
└── availability.rs
```

Business operation orchestration belongs to the application layer.

The local-runtime only provides the execution environment and authorised dependencies.

### 38\. Offline operation

```text
src/offline_operation/
├── mod.rs
├── operating_mode.rs
├── mode_transition.rs
├── capability_availability.rs
├── disconnected_startup.rs
├── disconnected_operation.rs
├── reconnection.rs
├── external_dependency_status.rs
├── air_gap_configuration.rs
└── user_visible_status.rs
```

This subsystem determines how the installation behaves when disconnected.

It does not implement replication, conflict resolution or offline financial authority.

### 39\. Synchronisation binding

```text
src/synchronisation_binding/
├── mod.rs
├── configuration.rs
├── provider_binding.rs
├── activation.rs
├── deactivation.rs
├── connectivity_trigger.rs
├── background_execution_binding.rs
├── progress.rs
├── conflict_status.rs
├── manual_exchange.rs
└── recovery_binding.rs
```

Synchronisation shall be optional.

Local operation must not require synchronisation to be enabled.

The authoritative offline-sync crate owns change exchange, ordering, replication and conflict handling.

### 40\. Federation binding

```text
src/federation_binding/
├── mod.rs
├── configuration.rs
├── participant_binding.rs
├── trust_binding.rs
├── connection_binding.rs
├── exchange_binding.rs
├── availability.rs
└── disconnection.rs
```

Federation shall be available where supported and authorised.

The local application shall not implement its own consensus, federation protocol or cross-organisation trust engine.

### 41\. Worker binding

```text
src/worker_binding/
├── mod.rs
├── local_worker_configuration.rs
├── workload_registration.rs
├── embedded_worker_binding.rs
├── background_execution.rs
├── suspension.rs
├── resumption.rs
└── shutdown.rs
```

Local background work shall use shared worker contracts and the shared runtime.

The dedicated `apps/worker/` executable shall not need to run separately for ordinary single-device operation.

### 42\. Automation binding

```text
src/automation_binding/
├── mod.rs
├── configuration.rs
├── activation.rs
├── local_trigger_binding.rs
├── clock_trigger_binding.rs
├── event_trigger_binding.rs
├── action_binding.rs
├── missed_execution_binding.rs
└── status.rs
```

Recurring transactions, scheduled business operations and other automation shall use the existing automation authority.

The local application provides the opportunity to execute them when operating conditions permit.

It must not invent a second automation rule language.

### 43\. Documents binding

```text
src/documents_binding/
├── mod.rs
├── service_configuration.rs
├── local_content_binding.rs
├── file_selection.rs
├── document_import.rs
├── document_export.rs
├── document_preview_binding.rs
├── printing_binding.rs
├── protected_temporary_content.rs
└── availability.rs
```

The local application shall support all document families made available by the authoritative documents and domain crates.

It shall not define independent invoice, receipt, journal voucher or other business document schemas.

### 44\. Multimodal and OCR+ binding

```text
src/multimodal_binding/
├── mod.rs
├── configuration.rs
├── camera_input.rs
├── image_input.rs
├── audio_input.rs
├── file_input.rs
├── streaming_input.rs
├── local_processing_binding.rs
├── model_availability.rs
├── resource_policy_binding.rs
├── review_binding.rs
└── availability.rs
```

This subsystem connects local device inputs to Vimbai's multimodal and OCR+ capabilities.

OCR algorithms, model inference, extraction, classification and document understanding remain outside local-runtime.

### 45\. External integrations binding

```text
src/integration_binding/
├── mod.rs
├── configuration.rs
├── provider_availability.rs
├── credential_reference.rs
├── connectivity_binding.rs
├── outbound_execution_binding.rs
├── deferred_operation_binding.rs
└── status.rs
```

External integrations must remain optional for core local operation.

An unavailable banking provider or cloud service must not prevent an authorised user from opening a local Book.

### 46\. Events binding

```text
src/events_binding/
├── mod.rs
├── configuration.rs
├── local_event_provider.rs
├── lifecycle_event_binding.rs
├── connectivity_event_binding.rs
├── platform_event_binding.rs
├── delivery_status.rs
└── shutdown_binding.rs
```

The local application publishes local lifecycle facts through the authoritative event infrastructure.

It shall not implement another event bus.

### 47\. Notifications binding

```text
src/notifications_binding/
├── mod.rs
├── configuration.rs
├── platform_delivery_binding.rs
├── local_notification_binding.rs
├── permission_binding.rs
├── privacy_binding.rs
└── availability.rs
```

Notification content, rules, scheduling and delivery state remain owned by the notifications platform.

The local application integrates operating-system notification capabilities.

### 48\. Local administration

```text
src/administration/
├── mod.rs
├── installation_status.rs
├── configuration_management.rs
├── profile_management.rs
├── local_endpoint_management.rs
├── service_status.rs
├── storage_status.rs
├── maintenance_binding.rs
├── security_status.rs
└── administrative_access.rs
```

Local administration manages the installation, not the financial authority of the Books it hosts.

### 49\. Backup binding

```text
src/backup_binding/
├── mod.rs
├── configuration.rs
├── backup_request.rs
├── destination.rs
├── local_destination.rs
├── removable_destination.rs
├── network_destination.rs
├── snapshot_binding.rs
├── encryption_binding.rs
├── manifest_binding.rs
├── verification_binding.rs
├── scheduling_binding.rs
└── progress.rs
```

The local application coordinates backup destinations and backup execution.

Consistent snapshots, encryption, integrity verification and Book backup formats shall use their authoritative implementations.

### 50\. Restoration binding

```text
src/restoration_binding/
├── mod.rs
├── source.rs
├── discovery.rs
├── manifest_validation.rs
├── compatibility_binding.rs
├── authorisation_binding.rs
├── decryption_binding.rs
├── staging.rs
├── restore_binding.rs
├── verification.rs
├── activation.rs
└── rollback.rs
```

Restoration shall not overwrite a working installation until the restored data has been verified and authorised for activation.

### 51\. Local recovery

```text
src/recovery/
├── mod.rs
├── recovery_state.rs
├── startup_recovery.rs
├── interrupted_startup.rs
├── interrupted_shutdown.rs
├── interrupted_upgrade.rs
├── interrupted_restore.rs
├── instance_recovery.rs
├── storage_recovery_binding.rs
├── ledger_verification_binding.rs
├── security_recovery_binding.rs
├── restricted_mode.rs
└── recovery_report.rs
```

Local recovery coordinates recovery across components.

It shall never repair a ledger by silently deleting or rewriting committed journal entries.

### 52\. Upgrades

```text
src/upgrades/
├── mod.rs
├── installed_version.rs
├── compatibility.rs
├── upgrade_plan.rs
├── package_verification.rs
├── prerequisites.rs
├── backup_preparation.rs
├── staging.rs
├── migration_binding.rs
├── activation.rs
├── post_upgrade_verification.rs
├── rollback.rs
└── interrupted_upgrade.rs
```

The local application shall support safe upgrade coordination, including offline installation packages.

Distribution channels and operating-system package managers remain responsible for their own update mechanisms.

### 53\. Portability

```text
src/portability/
├── mod.rs
├── installation_export.rs
├── installation_import.rs
├── device_transfer.rs
├── portable_configuration.rs
├── path_relocation.rs
├── book_transfer_binding.rs
├── credential_transfer_policy.rs
├── compatibility.rs
└── verification.rs
```

A user shall be able to move Vimbai to another supported device without recreating their financial history.

Transfer of protected credentials must be explicitly authorised and use the security infrastructure.

### 54\. Power integration

```text
src/power/
├── mod.rs
├── power_source.rs
├── battery_state.rs
├── power_event.rs
├── power_policy_binding.rs
├── low_power_mode.rs
├── suspend_binding.rs
├── resume_binding.rs
├── critical_power_shutdown.rs
└── status.rs
```

This subsystem translates device power information into shared runtime policy.

It shall not implement another workload scheduler.

### 55\. Resource binding

```text
src/resource_binding/
├── mod.rs
├── device_resource_context.rs
├── resource_configuration.rs
├── memory_pressure_binding.rs
├── storage_pressure_binding.rs
├── processor_availability.rs
├── thermal_pressure_binding.rs
├── workload_policy_binding.rs
└── status.rs
```

Resource management algorithms remain within `crates/platform/runtime/`.

The local application supplies device-specific information and configuration.

### 56\. Privacy

```text
src/privacy/
├── mod.rs
├── local_privacy_configuration.rs
├── telemetry_preferences.rs
├── outbound_data_policy.rs
├── local_content_visibility.rs
├── diagnostic_redaction_binding.rs
├── notification_privacy.rs
└── consent_binding.rs
```

No mandatory telemetry, advertising infrastructure or undisclosed external data transfer shall be required for local operation.

Privacy enforcement shall use authoritative security and privacy policies.

### 57\. Observability

```text
src/observability/
├── mod.rs
├── configuration.rs
├── logging_binding.rs
├── metrics_binding.rs
├── tracing_binding.rs
├── startup_observation.rs
├── lifecycle_observation.rs
├── local_log_destination.rs
└── redaction_binding.rs
```

The local application shall configure and expose operational observations.

It shall not duplicate the shared runtime's observability infrastructure.

### 58\. Health

```text
src/health/
├── mod.rs
├── local_health.rs
├── liveness.rs
├── readiness.rs
├── startup_status.rs
├── storage_status.rs
├── component_status.rs
├── profile_status.rs
├── degraded_status.rs
└── health_response_binding.rs
```

Health shall distinguish a running process from an installation ready to execute financial operations.

The existing `/health` contract shall be preserved through the API binding.

### 59\. Diagnostics

```text
src/diagnostics/
├── mod.rs
├── installation_check.rs
├── configuration_check.rs
├── directory_check.rs
├── permissions_check.rs
├── endpoint_check.rs
├── storage_check_binding.rs
├── runtime_check_binding.rs
├── security_check_binding.rs
├── integrity_check_binding.rs
├── compatibility_check.rs
├── report.rs
└── export.rs
```

Diagnostic output shall be safe to share only after appropriate redaction and user approval.

### 60\. Operating-system integration

```text
src/platform/
├── mod.rs
├── contracts.rs
├── selection.rs
│
├── linux/
│   ├── mod.rs
│   ├── directories.rs
│   ├── lifecycle.rs
│   ├── service_binding.rs
│   ├── permissions.rs
│   └── removable_storage.rs
│
├── windows/
│   ├── mod.rs
│   ├── directories.rs
│   ├── lifecycle.rs
│   ├── service_binding.rs
│   ├── protected_storage_binding.rs
│   └── removable_storage.rs
│
├── macos/
│   ├── mod.rs
│   ├── directories.rs
│   ├── lifecycle.rs
│   ├── service_binding.rs
│   ├── protected_storage_binding.rs
│   └── removable_storage.rs
│
├── android/
│   ├── mod.rs
│   ├── application_context.rs
│   ├── directories.rs
│   ├── lifecycle.rs
│   ├── background_execution.rs
│   ├── protected_storage_binding.rs
│   └── document_provider_binding.rs
│
├── ios/
│   ├── mod.rs
│   ├── application_context.rs
│   ├── directories.rs
│   ├── lifecycle.rs
│   ├── background_execution.rs
│   ├── protected_storage_binding.rs
│   └── document_provider_binding.rs
│
└── portable/
    ├── mod.rs
    ├── directories.rs
    ├── capabilities.rs
    └── unsupported.rs
```

Platform-specific code shall remain confined to actual operating-system integration.

Mobile application interfaces and native packaging must follow the existing client architecture. Unsupported platform functionality shall be reported explicitly rather than simulated.

### 61\. Compatibility

```text
src/compatibility/
├── mod.rs
├── legacy_arguments.rs
├── legacy_environment.rs
├── legacy_profiles.rs
├── legacy_directory_layout.rs
├── legacy_signing_secret.rs
├── legacy_health_contract.rs
├── api_compatibility.rs
├── storage_compatibility.rs
└── migration_report.rs
```

Existing installations must remain usable throughout restructuring.

Compatibility code shall have explicit migration and retirement criteria.

### 62\. Errors

```text
src/errors/
├── mod.rs
├── configuration.rs
├── startup.rs
├── installation.rs
├── hosting.rs
├── permissions.rs
├── platform.rs
├── compatibility.rs
├── dependency.rs
├── recovery.rs
├── upgrade.rs
├── shutdown.rs
├── mapping.rs
└── presentation.rs
```

Errors shall preserve authoritative component error identities while providing local installation context.

No financial failure shall be converted into a successful response.

### PART III — LOCAL APPLICATION EXECUTION CONTRACTS

### 63\. Application startup sequence

The application shall follow a controlled startup sequence.

* Load and validate installation configuration.

* Resolve operating-system directories and capabilities.

* Acquire authorised installation ownership.

* Initialise security and protected key references.

* Open the authoritative local storage backend.

* Perform required recovery and migration checks.

* Construct the shared execution runtime.

* Assemble application and domain services.

* Resolve deployment capabilities.

* Construct the shared API engine and gateway.

* Bind the configured local transport.

* Verify application readiness.

* Accept authorised client operations.

A failure during startup must leave the installation in a recoverable state.

The application must not announce readiness merely because a network socket has been successfully bound.

### 64\. Application lifecycle state machine

```mermaid
stateDiagram-v2
    [*] --> Stopped
    Stopped --> Initialising
    Initialising --> Validating
    Validating --> Recovering
    Validating --> Starting
    Recovering --> Starting
    Recovering --> Restricted
    Starting --> Ready
    Starting --> Failed
    Ready --> Degraded
    Degraded --> Ready
    Ready --> Suspending
    Degraded --> Suspending
    Suspending --> Suspended
    Suspended --> Starting
    Ready --> Draining
    Degraded --> Draining
    Restricted --> Draining
    Draining --> Stopped
    Failed --> Stopped
```

Each transition must have documented preconditions, postconditions and failure behaviour.

Financial transaction state shall remain independent of application lifecycle state.

### 65\. Transaction execution

When a user enters a transaction locally:

```mermaid
flowchart TD
    A[Local Vimbai client] --> B[Local application transport]
    B --> C[Shared gateway]
    C --> D[Shared API engine]
    D --> E[Authoritative identity and security checks]
    E --> F[Application orchestration]
    F --> G[Relevant business domain]
    G --> H[Accounting treatment]
    H --> I[Ledger posting authority]
    I --> J[Database transaction]
    J --> K[Committed result]
    K --> L[Financial views and events]
    L --> M[Local client response]
```

The local application shall not perform its own financial calculations between these stages.

A transaction shall be reported as committed only after the authoritative persistence and ledger contracts confirm the applicable durability guarantees.

### 66\. Continuous financial reporting

Local users shall be able to request financial information at any supported reporting time without waiting for the end of a month or financial year.

This includes:

* General ledger.

* Trial balance.

* Statement of financial position.

* Statement of profit or loss.

* Cash flow statement.

* Changes in equity.

* Receivables and payables.

* Inventory valuations.

* Budget comparisons.

* Management accounts.

* Other authorised domain reports.

The local-runtime shall make these capabilities available through the shared API.

The accounting, reporting and ledger-services crates remain responsible for calculation, interpretation and consistency.

Closing a financial period shall not be a prerequisite for viewing an interim statement.

### 67\. Offline-first operation

Offline operation must be a normal deployment condition, not an emergency fallback.

| Capability                   | Expected offline behaviour                         |
| ---------------------------- | -------------------------------------------------- |
| Local authentication         | Available under applicable offline security policy |
| Book creation                | Available where locally authorised                 |
| Transaction recording        | Available within established financial authority   |
| Ledger posting               | Available through the same ledger authority        |
| Financial statements         | Available from committed local information         |
| Document creation            | Available                                          |
| Document scanning            | Available where local processing is installed      |
| Budgeting                    | Available where enabled and entitled               |
| Inventory operations         | Available within local operational authority       |
| Payroll processing           | Available with applicable local rules and data     |
| Automation                   | Available when the device can execute it           |
| Backup                       | Available to authorised local destinations         |
| Synchronisation              | Deferred while disconnected                        |
| External bank feeds          | Unavailable or deferred                            |
| Remote identity verification | Subject to offline authentication policy           |
| Federation                   | Deferred or restricted while disconnected          |

Unavailable external capabilities must not cause unrelated local operations to fail.

### 68\. Offline financial authority

Offline operation does not mean unrestricted financial authority.

For example, if several devices share the same organisation's Book, each device cannot independently assume that it controls all available funds, inventory or other scarce resources.

The local application shall consume authoritative mechanisms for:

* Delegated authority.

* Offline permissions.

* Authority expiration.

* Resource allocation.

* Revocation evidence.

* Operation reconciliation.

* Conflict status.

* Security obligations.

The security, application, relevant domains and offline-sync components determine these rules.

The local application shall expose their decisions without weakening them.

### 69\. Local and connected execution parity

An equivalent authorised transaction, using equivalent authoritative inputs and applicable policy versions, shall produce equivalent financial results whether executed through:

| Deployment                       | Application                                 |
| -------------------------------- | ------------------------------------------- |
| Single offline device            | vimbai-local                                |
| Connected server                 | vimbai-api                                  |
| Self-hosted deployment           | Applicable server application               |
| Organisational edge installation | Local or server deployment                  |
| Federated installation           | Applicable authorised execution environment |

Differences in connectivity, hardware, deployment configuration or execution scheduling must not change accounting treatment.

Vimbai shall not have separate accounting implementations for mobile, desktop and server environments.

### 70\. Local database integrity

The application shall integrate the database adapter's capabilities for:

* Atomic transactions.

* Durable commits.

* Concurrent access.

* Schema migration.

* Database integrity checks.

* Consistent snapshots.

* Backup.

* Restoration.

* Crash recovery.

* Storage exhaustion handling.

* Ledger persistence.

SQLite database files, associated transaction files and protected content must be treated as coordinated storage.

Copying a live `store.db` file alone shall not be considered a verified backup procedure.

### 71\. Monetary correctness

The local application shall use Vimbai's authoritative monetary representation.

It shall not:

* Convert money to floating-point values.

* Introduce local rounding rules.

* Change monetary precision.

* Maintain independent currency definitions.

* Recalculate journal balances.

* Modify financial results for display convenience.

The established six-decimal wire representation and authoritative exact monetary arithmetic shall be preserved through the existing Common and wire contracts.

Display precision remains separate from financial storage and calculation precision.

### 72\. Security enforcement

Local-runtime must remain subject to the same security requirements as connected Vimbai.

| Security area     | Local-runtime responsibility                  |
| ----------------- | --------------------------------------------- |
| Authentication    | Integrate authoritative identity provider     |
| Authorisation     | Enforce authoritative decisions               |
| RBAC              | Supply verified role context                  |
| ABAC              | Supply verified attribute context             |
| Zero trust        | Preserve verified trust boundaries            |
| Encryption        | Configure authoritative protection mechanisms |
| Key management    | Use protected key references                  |
| MFA               | Invoke authoritative authentication flows     |
| Audit             | Publish required operational evidence         |
| Device security   | Supply verified device context                |
| Offline security  | Enforce delegated offline authority           |
| Incident response | Integrate quarantine and recovery decisions   |
| Privacy           | Enforce authorised local data handling        |

No local administrator shall automatically receive permission to modify committed financial history.

### 73\. Local key protection

The existing signing secret mechanism shall be replaced or strengthened through a controlled migration.

The target design shall support, where available:

* Android Keystore integration.

* Apple Keychain integration.

* Windows protected credential storage.

* Linux protected credential storage.

* Authorised encrypted file-based protection.

* Portable protected recovery material.

* Key rotation.

* Key revocation.

* Recovery from authorised backups.

The local application must distinguish unavailable keys from missing keys.

It must never silently regenerate a key when doing so would make existing encrypted data inaccessible or invalidate important identity relationships.

### 74\. Multi-user local operation

A local installation may serve multiple authorised users.

For example, an organisation may operate Vimbai on a local office computer while other authorised devices connect over the local network.

The application must preserve:

* Separate user identities.

* Independent sessions.

* Book membership.

* Organisation membership.

* Access restrictions.

* Security obligations.

* Transaction attribution.

* Audit evidence.

The local application shall not equate physical access to the host computer with financial authority.

### 75\. Multi-Book operation

A single installation shall support multiple Books without requiring a separate application installation for each.

Examples include personal, household, community, sole trader, company and other supported Books.

Book-specific capabilities shall be resolved from authoritative Book configuration and entitlement contracts.

Adding a new Book type shall not require rewriting the local-runtime application.

### 76\. Monetisation integration

Local-runtime shall not contain subscription prices, commercial tier definitions or Book-specific monetisation rules.

It shall consume authoritative entitlement decisions.

The design shall support:

* Locally available entitlement evidence.

* Offline entitlement verification.

* Book-specific capability availability.

* Explicit entitlement expiration behaviour.

* Reconnection and entitlement reconciliation.

* User-visible explanations for unavailable paid capabilities.

An unavailable subscription server must not be mistaken for a verified subscription cancellation.

The exact offline entitlement policy remains the responsibility of the monetisation and security components.

### 77\. Resource-constrained devices

The application shall support operation on devices with limited resources.

| Constraint                | Application behaviour                                  |
| ------------------------- | ------------------------------------------------------ |
| Limited RAM               | Supply resource-pressure information to shared runtime |
| Limited CPU               | Request appropriate runtime resource policy            |
| Limited storage           | Restrict nonessential writes and expose storage status |
| Low battery               | Request power-aware execution                          |
| High temperature          | Supply thermal-pressure information                    |
| Slow storage              | Use authoritative workload and storage governance      |
| Intermittent connectivity | Defer external operations                              |
| No connectivity           | Continue supported local operations                    |

There shall be no arbitrary compiled business limit on the number of Books, accounts, documents or transactions.

Physical resource limits must nevertheless be respected.

### 78\. Power failure resilience

The application shall anticipate abrupt power loss, operating-system termination and device battery exhaustion.

The recovery design must ensure:

* Committed financial operations remain durable under the applicable storage guarantees.

* Incomplete operations are not reported as committed.

* Uncertain outcomes can be reconciled using authoritative operation identities.

* Interrupted backups are not advertised as complete.

* Interrupted upgrades remain recoverable.

* Restarting does not duplicate previously committed transactions.

* Recovery does not silently erase financial history.

The application must remain correct even when it receives no opportunity to perform graceful shutdown.

### 79\. Graceful shutdown

When shutdown is possible, the application shall:

```text
Stop accepting new operations
    ↓
Request shared runtime draining
    ↓
Allow authorised in-flight operations to reach safe states
    ↓
Resolve or record uncertain outcomes
    ↓
Suspend background work
    ↓
Close application services
    ↓
Close authoritative storage
    ↓
Release installation ownership
    ↓
Terminate
```

The shared runtime shall own workload draining, cancellation and execution deadlines.

The local application coordinates the overall installation shutdown.

### 80\. Background operation

The application shall support local background operations where permitted by the operating system.

These may include document processing, backups, synchronisation, authorised automation and report preparation.

Mobile operating systems may suspend or terminate applications. Vimbai must not promise uninterrupted background execution on platforms that do not permit it.

Missed scheduled operations shall be reconciled through the authoritative automation and runtime contracts when execution resumes.

### 81\. Adaptive execution

The local application shall integrate the adaptive execution capabilities specified in `RUNTIME-DESIGN.md`.

It shall supply installation-specific information concerning:

* Device capabilities.

* Available power.

* Network conditions.

* Storage availability.

* User-selected operating mode.

* Foreground and background state.

* Enabled services.

* Local deployment policy.

The shared runtime determines execution scheduling, parallelism, resource allocation and workload supervision.

There shall be one reusable execution infrastructure, not separate implementations for local and connected Vimbai.

### PART IV — DOCUMENTS, DATA AND PORTABILITY

### 82\. Universal document support

The local application shall make the document capabilities discussed across Vimbai's domain and platform designs available locally, subject to installed capabilities and authorisation.

| Document family        | Examples                                                         |
| ---------------------- | ---------------------------------------------------------------- |
| Sales and commercial   | Quotations, sales orders, invoices, receipts, credit notes       |
| Procurement            | Requisitions, RFQs, purchase orders, goods received notes        |
| Accounting             | Journals, vouchers, ledgers, trial balances, statements          |
| Inventory              | Stock cards, movement records, count sheets, valuation reports   |
| Human resources        | Employment records, contracts, attendance records                |
| Payroll                | Payslips, payroll registers, deductions and contribution reports |
| Legal                  | Agreements, contracts, amendments and legal evidence             |
| Governance             | Resolutions, minutes, policies and authorisations                |
| Taxation               | Returns, assessments, tax invoices and supporting schedules      |
| Banking                | Statements, reconciliation reports and banking evidence          |
| Treasury               | Cash position, funding and liquidity reports                     |
| Assets                 | Asset registers, acquisition, maintenance and disposal records   |
| Budgeting              | Budgets, forecasts and variance reports                          |
| Manufacturing          | Production orders, material records and production reports       |
| Transport              | Tickets, manifests, waybills and proof of delivery               |
| Insurance              | Policies, claims and supporting evidence                         |
| Actuarial              | Valuation reports and supporting schedules                       |
| Audit                  | Working papers, findings and evidence records                    |
| Risk and compliance    | Risk registers, assessments and compliance evidence              |
| Projects               | Plans, progress reports and project expenditure records          |
| Government             | Public financial and administrative documents                    |
| Community and NPO      | Contributions, donations, grants and expenditure records         |
| Personal and household | Receipts, statements and personal financial records              |
| General administration | Correspondence, forms, registers and attachments                 |

These are supported document families, not hardcoded document definitions inside local-runtime.

The Documents platform and respective domains shall own the schemas, templates, lifecycle rules and business meaning.

### 83\. Document processing lifecycle

The local application shall expose the authoritative document workflow:

```text
Create / Receive / Scan / Import
    ↓
Classify
    ↓
Extract
    ↓
Validate
    ↓
Review
    ↓
Authorise
    ↓
Sign where applicable
    ↓
Process through relevant domain
    ↓
Post through ledger authority where required
    ↓
Issue / Distribute
    ↓
Verify
    ↓
Archive
```

Not every document produces a financial transaction.

Scanning a document must not automatically create an authorised journal entry.

### 84\. Local multimodal processing

Where supported by the device and installed components, users shall be able to process:

* Paper receipts.

* Invoices.

* Bank statements.

* Handwritten records.

* Photographs.

* Scanned documents.

* Structured files.

* Audio input.

* Video or camera streams.

* Existing digital financial records.

Local processing shall use the authoritative multimodal infrastructure.

External AI or OCR services shall not be mandatory for core bookkeeping.

### 85\. Migration from other systems

The local application shall integrate migration capabilities for users moving from:

| Source                       | Migration capability                     |
| ---------------------------- | ---------------------------------------- |
| Paper accounting books       | OCR+, extraction and reviewed import     |
| Spreadsheets                 | Structured import                        |
| Existing accounting software | Supported migration adapters             |
| Bank statements              | Authorised statement import              |
| Legacy Vimbai installations  | Compatibility migration                  |
| Another Vimbai device        | Authorised Book or installation transfer |
| Removable storage            | Verified backup or portable Book import  |

Imported records shall be validated by the appropriate authoritative components.

Historical transactions must not be reposted merely because their storage location changes.

### 86\. Local data directory structure

A proposed installation layout is:

```text
vimbai-data/
├── installation/
│   ├── manifest.json
│   └── version.json
│
├── configuration/
│   ├── local.toml
│   └── profiles/
│
├── storage/
│   ├── store.db
│   └── backend-managed-files/
│
├── protected/
│   └── provider-managed-references/
│
├── books/
│   └── book-service-managed-data/
│
├── documents/
│   └── document-service-managed-content/
│
├── backups/
├── recovery/
├── migrations/
├── logs/
├── diagnostics/
├── cache/
├── temporary/
└── instance/
```

This is a logical installation layout. The database, Book, documents and security components shall determine their authoritative internal storage formats.

Sensitive credentials must not be stored as unprotected configuration files.

### 87\. Portable Book integration

The local application shall support the proposed portable Book infrastructure where implemented.

| Proposed format | Purpose                         |
| --------------- | ------------------------------- |
| .vbook          | Portable individual Book        |
| .vbooks         | Portable collection of Books    |
| .vbackup        | Verified backup package         |
| .vdelta         | Authorised incremental exchange |
| .vdoc           | Portable document               |
| .vtemplate      | Portable template               |

The local application shall not define competing file formats.

Format specifications, encryption, manifests, compatibility and integrity verification belong to their respective authoritative components.

### 88\. Removable storage

Users shall be able to select supported removable storage destinations for backups and authorised portable data.

Examples include memory cards, USB drives and external hard drives.

The application shall handle:

* Storage removal during an operation.

* Insufficient destination capacity.

* Read-only media.

* Corrupted media.

* Incompatible filesystems.

* Interrupted transfers.

* Duplicate backup packages.

* Verification failures.

Removable storage should normally be used for verified backups and portable exchange. Hosting a live database on removable media must depend on the database adapter's supported durability and locking guarantees.

### 89\. Backup and restoration contract

A complete installation backup shall coordinate the required authoritative backup material, potentially including:

```text
Backup package
├── Backup manifest
├── Database-consistent snapshot
├── Book metadata
├── Required document content
├── Configuration
├── Schema compatibility information
├── Component version information
├── Integrity evidence
└── Authorised protected recovery material
```

The backup must be verifiable before being advertised as successful.

Restoring a backup must preserve the distinction between financial history and newly executed operations.

### 90\. Long-term independence

Users shall not lose access to their locally stored financial records solely because:

* Internet connectivity is unavailable.

* A cloud provider becomes unavailable.

* Vimbai's managed infrastructure experiences an outage.

* A device is replaced.

* An external integration is discontinued.

* A supported installation is upgraded.

This requires documented portable formats, compatible readers, verified backups, protected key recovery and long-term migration support.

It does not mean that unsupported future hardware or operating systems can be guaranteed to run an unchanged binary forever.

### PART V — CONFIGURATION, CONTRACTS AND DEPLOYMENT FILES

### 91\. Contract directory

```text
contracts/
├── LOCAL-APPLICATION-CONTRACT.md
├── STARTUP-CONTRACT.md
├── SHUTDOWN-CONTRACT.md
├── CONFIGURATION-CONTRACT.md
├── INSTALLATION-CONTRACT.md
├── INSTANCE-CONTRACT.md
├── HOSTING-CONTRACT.md
├── PROFILE-CONTRACT.md
├── CAPABILITY-CONTRACT.md
├── PLATFORM-CONTRACT.md
├── LOCAL-ACCESS-CONTRACT.md
├── SECURITY-BINDING-CONTRACT.md
├── IDENTITY-BINDING-CONTRACT.md
├── TENANCY-BINDING-CONTRACT.md
├── BOOK-BINDING-CONTRACT.md
├── STORAGE-BINDING-CONTRACT.md
├── RUNTIME-BINDING-CONTRACT.md
├── API-BINDING-CONTRACT.md
├── GATEWAY-BINDING-CONTRACT.md
├── OFFLINE-OPERATION-CONTRACT.md
├── SYNCHRONISATION-BINDING-CONTRACT.md
├── FEDERATION-BINDING-CONTRACT.md
├── DOCUMENTS-BINDING-CONTRACT.md
├── MULTIMODAL-BINDING-CONTRACT.md
├── BACKUP-BINDING-CONTRACT.md
├── RESTORATION-BINDING-CONTRACT.md
├── RECOVERY-CONTRACT.md
├── UPGRADE-CONTRACT.md
├── PORTABILITY-CONTRACT.md
├── POWER-INTEGRATION-CONTRACT.md
├── PRIVACY-CONTRACT.md
├── HEALTH-CONTRACT.md
├── DIAGNOSTICS-CONTRACT.md
└── COMPATIBILITY-CONTRACT.md
```

These contracts shall specify the local application's obligations at each boundary.

They must reference existing authoritative contracts instead of copying their internal specifications.

### 92\. Machine-readable specifications

```text
specifications/
├── configuration/
│   ├── local-configuration.schema.json
│   └── configuration-version.schema.json
│
├── installation/
│   ├── installation-manifest.schema.json
│   └── installation-state.schema.json
│
├── profiles/
│   ├── profile-reference.schema.json
│   └── effective-profile.schema.json
│
├── lifecycle/
│   ├── application-state.schema.json
│   ├── startup-report.schema.json
│   └── shutdown-report.schema.json
│
├── hosting/
│   └── endpoint-descriptor.schema.json
│
├── health/
│   ├── local-health.schema.json
│   └── readiness.schema.json
│
├── recovery/
│   └── recovery-report.schema.json
│
├── diagnostics/
│   └── diagnostic-report.schema.json
│
└── compatibility/
    └── compatibility-report.schema.json
```

These schemas shall describe local application-specific information.

Existing API, financial, document, runtime and storage schemas must be referenced rather than redefined.

### 93\. Configuration files

```text
configuration/
├── README.md
├── defaults.toml
├── local.example.toml
│
├── environments/
│   ├── development.toml
│   ├── testing.toml
│   └── production.toml
│
├── platforms/
│   ├── linux.toml
│   ├── windows.toml
│   ├── macos.toml
│   ├── android.toml
│   └── ios.toml
│
└── policies/
    ├── local-network.toml
    ├── disconnected.toml
    ├── air-gapped.toml
    └── privacy.toml
```

Security policies in this directory shall be references or validated deployment configuration for the authoritative security system, not independent policy engines.

### 94\. Profile definitions

```text
profiles/
├── README.md
├── core.toml
├── full.toml
├── minimal.toml
├── air-gapped.toml
├── edge.toml
└── custom.example.toml
```

Profiles shall use authoritative service identifiers and dependency declarations.

The existing `CORE_MEMBERS` constant shall be migrated into the validated profile mechanism without changing existing core behaviour unintentionally.

### 95\. Packaging

```text
packaging/
├── README.md
│
├── linux/
│   ├── package-manifest.toml
│   ├── vimbai-local.service
│   └── installation.md
│
├── windows/
│   ├── package-manifest.toml
│   └── installation.md
│
├── macos/
│   ├── package-manifest.toml
│   └── installation.md
│
├── android/
│   ├── integration-contract.md
│   └── packaging-requirements.md
│
├── ios/
│   ├── integration-contract.md
│   └── packaging-requirements.md
│
└── portable/
    ├── package-manifest.toml
    └── installation.md
```

Packaging shall coordinate with existing repository distribution and client projects.

It must not create duplicate Android or iOS applications.

### 96\. Deployment

```text
deployment/
├── README.md
│
├── desktop/
│   ├── configuration.example.toml
│   └── deployment.md
│
├── mobile/
│   ├── configuration.example.toml
│   └── deployment.md
│
├── edge/
│   ├── configuration.example.toml
│   └── deployment.md
│
├── local-network/
│   ├── configuration.example.toml
│   └── deployment.md
│
├── air-gapped/
│   ├── configuration.example.toml
│   └── deployment.md
│
└── removable-backup/
    ├── configuration.example.toml
    └── deployment.md
```

Deployment files shall remain configurable and portable.

### PART VI — COMPREHENSIVE DOCUMENTATION ARCHITECTURE

### 97\. Master documentation

```text
LOCAL-RUNTIME-DESIGN.md
LOCAL-RUNTIME-CONTRACT.md
README.md
AGENTS.md
CHANGELOG.md
```

| Document                  | Responsibility                                      |
| ------------------------- | --------------------------------------------------- |
| LOCAL-RUNTIME-DESIGN.md   | Complete local application architecture             |
| LOCAL-RUNTIME-CONTRACT.md | Normative local application requirements            |
| README.md                 | Build, installation, configuration and usage        |
| AGENTS.md                 | Engineering and maintenance requirements            |
| CHANGELOG.md              | Documented compatibility and implementation changes |

### 98\. Detailed documentation directory

```text
docs/
├── RESPONSIBILITY_BOUNDARIES.md
├── DEPENDENCY_CONTRACT.md
├── ARCHITECTURE.md
├── DATA_MODEL.md
├── INVARIANTS.md
├── IMPLEMENTATION_PLAN.md
├── VERIFICATION.md
├── READINESS.md
├── MIGRATION.md
│
├── architecture/
│   ├── APPLICATION_COMPOSITION.md
│   ├── EXECUTION_BOUNDARIES.md
│   ├── TRUST_BOUNDARIES.md
│   ├── LOCAL_DEPLOYMENT.md
│   ├── OFFLINE_ARCHITECTURE.md
│   ├── DATA_DIRECTORY_LAYOUT.md
│   ├── DEPLOYMENT_PROFILES.md
│   ├── CAPABILITY_DISCOVERY.md
│   ├── APPLICATION_LIFECYCLE.md
│   ├── PLATFORM_PORTABILITY.md
│   └── FAILURE_ISOLATION.md
│
├── integration/
│   ├── RUNTIME_INTEGRATION.md
│   ├── API_SERVER_INTEGRATION.md
│   ├── GATEWAY_INTEGRATION.md
│   ├── APPLICATION_INTEGRATION.md
│   ├── COMMON_INTEGRATION.md
│   ├── DATABASE_INTEGRATION.md
│   ├── WIRE_INTEGRATION.md
│   ├── LEDGER_CORE_BOUNDARY.md
│   ├── LEDGER_SERVICES_INTEGRATION.md
│   ├── ACCOUNTING_INTEGRATION.md
│   ├── SECURITY_INTEGRATION.md
│   ├── PLATFORM_IDENTITY_INTEGRATION.md
│   ├── ACCESS_CONTROL_INTEGRATION.md
│   ├── TENANCY_INTEGRATION.md
│   ├── BOOKS_INTEGRATION.md
│   ├── DOCUMENTS_INTEGRATION.md
│   ├── MULTIMODAL_INTEGRATION.md
│   ├── INTELLIGENCE_INTEGRATION.md
│   ├── OFFLINE_SYNC_INTEGRATION.md
│   ├── FEDERATION_INTEGRATION.md
│   ├── EVENTS_INTEGRATION.md
│   ├── CACHE_INTEGRATION.md
│   ├── NOTIFICATIONS_INTEGRATION.md
│   ├── ALERTS_INTEGRATION.md
│   ├── AUTOMATION_INTEGRATION.md
│   ├── WORKER_INTEGRATION.md
│   ├── INTEGRATIONS_PLATFORM.md
│   ├── ADMIN_INTEGRATION.md
│   ├── MONETISATION_INTEGRATION.md
│   └── DOMAIN_SERVICE_REGISTRATION.md
│
├── security/
│   ├── LOCAL_THREAT_MODEL.md
│   ├── DEVICE_TRUST.md
│   ├── LOCAL_AUTHENTICATION.md
│   ├── LOOPBACK_SECURITY.md
│   ├── LOCAL_NETWORK_SECURITY.md
│   ├── PROTECTED_STORAGE.md
│   ├── KEY_MIGRATION.md
│   ├── OFFLINE_AUTHORISATION.md
│   ├── BACKUP_SECURITY.md
│   ├── RESTORATION_SECURITY.md
│   ├── UPGRADE_SECURITY.md
│   ├── PRIVACY.md
│   └── DIAGNOSTIC_REDACTION.md
│
├── operations/
│   ├── INSTALLATION.md
│   ├── FIRST_RUN.md
│   ├── CONFIGURATION.md
│   ├── STARTUP.md
│   ├── SHUTDOWN.md
│   ├── SUSPENSION.md
│   ├── RESUMPTION.md
│   ├── LOCAL_NETWORK_OPERATION.md
│   ├── AIR_GAPPED_OPERATION.md
│   ├── RESOURCE_CONSTRAINED_OPERATION.md
│   ├── LOW_POWER_OPERATION.md
│   ├── STORAGE_MANAGEMENT.md
│   ├── BACKUP.md
│   ├── REMOVABLE_STORAGE.md
│   ├── RESTORATION.md
│   ├── DEVICE_TRANSFER.md
│   ├── UPGRADES.md
│   ├── ROLLBACK.md
│   ├── RECOVERY.md
│   ├── TROUBLESHOOTING.md
│   └── UNINSTALLATION.md
│
├── platforms/
│   ├── LINUX.md
│   ├── WINDOWS.md
│   ├── MACOS.md
│   ├── ANDROID.md
│   ├── IOS.md
│   └── PORTABLE_DEPLOYMENT.md
│
├── compatibility/
│   ├── EXISTING_CLI.md
│   ├── EXISTING_ENVIRONMENT_VARIABLES.md
│   ├── EXISTING_PROFILES.md
│   ├── EXISTING_STORAGE_LAYOUT.md
│   ├── EXISTING_SIGNING_SECRET.md
│   ├── EXISTING_HEALTH_API.md
│   ├── API_PARITY.md
│   └── VERSION_COMPATIBILITY.md
│
├── verification/
│   ├── TEST_STRATEGY.md
│   ├── OFFLINE_VERIFICATION.md
│   ├── FINANCIAL_PARITY.md
│   ├── SECURITY_VERIFICATION.md
│   ├── CRASH_RECOVERY_VERIFICATION.md
│   ├── POWER_FAILURE_VERIFICATION.md
│   ├── BACKUP_RESTORE_VERIFICATION.md
│   ├── PLATFORM_VERIFICATION.md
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
    └── ...documentation mirroring every source module
```

This documentation structure includes the relevant integration documents from the previous Vimbai designs without duplicating their complete specifications.

### 99\. Per-file documentation standard

Every substantive source file shall have an associated design contract covering:

| Section           | Required content                                 |
| ----------------- | ------------------------------------------------ |
| Purpose           | Why the file exists                              |
| Status            | Proposed, implemented, verified or deprecated    |
| Ownership         | Authoritative responsibility                     |
| Scope             | What the file handles                            |
| Non-scope         | What belongs elsewhere                           |
| Dependencies      | Permitted component dependencies                 |
| Consumers         | Expected callers                                 |
| Interfaces        | Published and internal interfaces                |
| Inputs            | Accepted data and context                        |
| Outputs           | Results and evidence                             |
| Preconditions     | Conditions before execution                      |
| Postconditions    | Required resulting state                         |
| Invariants        | Conditions that must remain true                 |
| State             | State transitions and ownership                  |
| Persistence       | Storage interactions                             |
| Concurrency       | Relevant shared runtime contracts                |
| Atomicity         | Required operation boundaries                    |
| Idempotency       | Retry and duplicate-operation obligations        |
| Determinism       | Reproducibility requirements                     |
| Security          | Trust and enforcement boundaries                 |
| Privacy           | Sensitive information handling                   |
| Offline operation | Disconnected behaviour                           |
| Resources         | Resource requirements and limits                 |
| Failure handling  | Expected failures                                |
| Recovery          | Safe recovery procedures                         |
| Compatibility     | Existing contracts and migrations                |
| Observability     | Operational evidence                             |
| Tests             | Required verification                            |
| Acceptance        | Implementation completion criteria               |
| Freeze criteria   | Conditions for declaring stability               |
| Traceability      | Related requirements and authoritative contracts |

Sections that are genuinely inapplicable shall say so explicitly.

The documentation must not invent complexity merely to fill every heading.

### PART VII — TESTING AND VERIFICATION

### 100\. Existing tests

The existing file shall be preserved:

```text
tests/offline.rs
```

The inspected portion confirms that the tests launch the real executable and communicate with it through a socket.

They are intended to verify actual on-device promises, including authentication, Book isolation and persistence across process restarts.

The existing mechanism that skips tests when the executable is missing must be strengthened for mandatory release verification.

### 101\. Expanded test architecture

```text
tests/
├── offline.rs
│
├── support/
│   ├── mod.rs
│   ├── application_process.rs
│   ├── temporary_installation.rs
│   ├── local_client.rs
│   ├── test_configuration.rs
│   ├── platform_environment.rs
│   ├── failure_injection.rs
│   └── assertions.rs
│
├── configuration/
│   ├── precedence.rs
│   ├── validation.rs
│   ├── compatibility.rs
│   └── redaction.rs
│
├── startup/
│   ├── first_start.rs
│   ├── repeated_start.rs
│   ├── invalid_configuration.rs
│   ├── missing_dependencies.rs
│   ├── occupied_endpoint.rs
│   ├── invalid_profile.rs
│   └── readiness.rs
│
├── lifecycle/
│   ├── shutdown.rs
│   ├── restart.rs
│   ├── suspend_resume.rs
│   ├── background_foreground.rs
│   └── interrupted_shutdown.rs
│
├── security/
│   ├── unauthenticated_access.rs
│   ├── forged_context.rs
│   ├── book_isolation.rs
│   ├── organisation_isolation.rs
│   ├── key_protection.rs
│   ├── key_migration.rs
│   ├── key_read_failure.rs
│   ├── directory_permissions.rs
│   ├── local_network_access.rs
│   ├── offline_authority.rs
│   └── diagnostic_redaction.rs
│
├── profiles/
│   ├── core.rs
│   ├── full.rs
│   ├── custom.rs
│   ├── invalid_profile.rs
│   ├── unavailable_services.rs
│   └── dependency_validation.rs
│
├── storage/
│   ├── persistence.rs
│   ├── instance_ownership.rs
│   ├── storage_exhaustion.rs
│   ├── inaccessible_storage.rs
│   ├── interrupted_write.rs
│   └── migration.rs
│
├── parity/
│   ├── api_parity.rs
│   ├── accounting_parity.rs
│   ├── ledger_parity.rs
│   ├── reporting_parity.rs
│   └── authorisation_parity.rs
│
├── disconnected/
│   ├── no_network_startup.rs
│   ├── local_authentication.rs
│   ├── local_bookkeeping.rs
│   ├── local_documents.rs
│   ├── unavailable_provider.rs
│   ├── reconnect.rs
│   └── air_gapped_operation.rs
│
├── backup/
│   ├── local_backup.rs
│   ├── removable_backup.rs
│   ├── interrupted_backup.rs
│   ├── corrupted_backup.rs
│   └── verification.rs
│
├── restoration/
│   ├── complete_restore.rs
│   ├── incompatible_restore.rs
│   ├── interrupted_restore.rs
│   ├── protected_restore.rs
│   └── no_duplicate_posting.rs
│
├── recovery/
│   ├── process_crash.rs
│   ├── power_failure.rs
│   ├── interrupted_commit.rs
│   ├── uncertain_outcome.rs
│   └── repeated_recovery.rs
│
├── upgrades/
│   ├── compatible_upgrade.rs
│   ├── incompatible_upgrade.rs
│   ├── interrupted_upgrade.rs
│   ├── rollback.rs
│   └── data_preservation.rs
│
├── resources/
│   ├── memory_pressure.rs
│   ├── storage_pressure.rs
│   ├── processor_pressure.rs
│   ├── low_power.rs
│   └── workload_degradation.rs
│
├── platforms/
│   ├── linux.rs
│   ├── windows.rs
│   ├── macos.rs
│   ├── android.rs
│   └── ios.rs
│
└── architecture/
    ├── dependency_boundaries.rs
    ├── no_duplicate_runtime.rs
    ├── no_duplicate_ledger.rs
    ├── no_duplicate_security.rs
    ├── no_duplicate_database.rs
    └── service_registration.rs
```

The nested test modules must be connected to actual Cargo test targets. Creating test files alone is not sufficient.

### 102\. End-to-end acceptance scenarios

| Scenario                                    | Required outcome                                          |
| ------------------------------------------- | --------------------------------------------------------- |
| Install without internet                    | Supported local installation succeeds                     |
| Start with no cloud credentials             | Core local services remain available                      |
| Start with invalid profile                  | Explicit rejection                                        |
| Start with inaccessible secret              | Secure failure without silent replacement                 |
| Start two incompatible instances            | Ownership conflict detected                               |
| Record offline transaction                  | Authoritative posting succeeds                            |
| Restart application                         | Committed transaction remains available                   |
| Lose power during operation                 | Recovery preserves financial integrity                    |
| Retry uncertain transaction                 | No duplicate financial posting                            |
| Open another user's Book                    | Access denied                                             |
| Forge local identity headers                | Request rejected                                          |
| Enable remote access without security       | Activation refused                                        |
| Disconnect external provider                | Unrelated local services remain available                 |
| Fill local storage                          | Controlled failure without false success                  |
| Remove backup memory card                   | Backup marked incomplete                                  |
| Restore corrupted backup                    | Activation refused                                        |
| Restore valid backup                        | Financial history preserved                               |
| Upgrade installation                        | Compatible data retained                                  |
| Interrupt upgrade                           | Recoverable installation state                            |
| Suspend mobile application                  | Safe lifecycle transition                                 |
| Resume mobile application                   | Authoritative recovery and work reconciliation            |
| Compare local and server accounting         | Equivalent authoritative financial results                |
| Add new service                             | Manifest-driven registration without local business logic |
| Disable telemetry                           | Core application remains functional                       |
| Transfer Book to another device             | Verified history without reposting                        |
| Run on constrained hardware                 | Resource-aware execution                                  |
| Close financial period                      | Existing financial restrictions remain enforced           |
| Request interim statement                   | Available from committed information                      |
| Revoke offline authority                    | Operations restricted according to policy                 |
| Run release verification without executable | Verification fails explicitly                             |

### 103\. Benchmarks

```text
benches/
├── startup.rs
├── first_run.rs
├── restart.rs
├── application_composition.rs
├── profile_resolution.rs
├── local_request_overhead.rs
├── local_transaction_end_to_end.rs
├── local_report_end_to_end.rs
├── backup_coordination.rs
├── restoration_coordination.rs
├── memory_footprint.rs
└── shutdown.rs
```

Benchmarks shall measure application-level behaviour and integration overhead.

Detailed scheduler, database and ledger algorithm benchmarks remain within their respective crates.

### 104\. Verification fixtures

```text
fixtures/
├── configuration/
├── profiles/
├── installations/
├── legacy_installations/
├── books/
├── documents/
├── backups/
├── corrupted_backups/
├── migration_cases/
├── recovery_cases/
├── security_cases/
└── compatibility_cases/
```

Fixtures shall use synthetic or appropriately sanitised information.

Production user records and actual credentials shall never be committed as fixtures.

### PART VIII — FUNDAMENTAL INVARIANTS

### 105\. Normative local-runtime invariants

The following requirements shall remain binding throughout implementation.

| ID     | Invariant                                                                   |
| ------ | --------------------------------------------------------------------------- |
| LR-001 | Local-runtime shall not implement a second ledger                           |
| LR-002 | Local-runtime shall not implement a second execution runtime                |
| LR-003 | Local-runtime shall not implement independent accounting rules              |
| LR-004 | Local-runtime shall not implement a second API engine                       |
| LR-005 | Local-runtime shall not implement independent gateway checks                |
| LR-006 | Local-runtime shall not implement a second database engine                  |
| LR-007 | Local-runtime shall not implement independent identity algorithms           |
| LR-008 | Local-runtime shall not implement independent security decisions            |
| LR-009 | Local-runtime shall not implement a second synchronisation engine           |
| LR-010 | Local-runtime shall not implement independent document schemas              |
| LR-011 | All authored Rust shall forbid unsafe code                                  |
| LR-012 | Existing executable identity shall be preserved                             |
| LR-013 | Existing compatible CLI contracts shall be preserved                        |
| LR-014 | Unknown profiles shall be rejected                                          |
| LR-015 | Deployment profiles shall not override authorisation                        |
| LR-016 | Loopback shall remain the default network exposure                          |
| LR-017 | Remote access shall require explicit secure activation                      |
| LR-018 | Local access shall not imply authenticated identity                         |
| LR-019 | Device ownership shall not imply Book ownership                             |
| LR-020 | Organisation and Book isolation shall remain binding                        |
| LR-021 | Financial operations shall use authoritative exact monetary representations |
| LR-022 | Local and connected financial semantics shall remain equivalent             |
| LR-023 | No successful commit response before authoritative confirmation             |
| LR-024 | Uncertain transaction outcomes shall be explicitly reconciled               |
| LR-025 | Recovery shall not duplicate committed operations                           |
| LR-026 | Committed financial history shall not be silently rewritten                 |
| LR-027 | Missing keys shall be distinguished from inaccessible keys                  |
| LR-028 | Protected credentials shall not be exposed in logs                          |
| LR-029 | Security protection failures shall not be ignored                           |
| LR-030 | Startup readiness shall reflect actual component readiness                  |
| LR-031 | Failed startup shall leave recoverable installation state                   |
| LR-032 | Backup success shall require authoritative verification                     |
| LR-033 | Restoration shall require integrity and compatibility verification          |
| LR-034 | Interrupted upgrades shall remain recoverable                               |
| LR-035 | Offline operation shall not require mandatory cloud access                  |
| LR-036 | Unavailable integrations shall not disable unrelated local services         |
| LR-037 | Offline operation shall respect delegated authority                         |
| LR-038 | Resource governance shall use the shared runtime                            |
| LR-039 | Device power events shall not change financial correctness                  |
| LR-040 | Application termination shall not erase committed financial history         |
| LR-041 | Background execution restrictions shall be reported accurately              |
| LR-042 | No arbitrary hardcoded business-scale ceilings                              |
| LR-043 | Physical resource exhaustion shall be handled explicitly                    |
| LR-044 | Adding a domain shall not require local business-rule implementation        |
| LR-045 | Adding a Book type shall not require rewriting local-runtime                |
| LR-046 | Entitlement decisions shall remain authoritative outside local-runtime      |
| LR-047 | External telemetry shall not be mandatory                                   |
| LR-048 | User financial data shall not be silently transmitted externally            |
| LR-049 | Installation removal shall not silently destroy Books                       |
| LR-050 | Mandatory verification shall not pass through skipped tests                 |
| LR-051 | Unsupported platform capabilities shall be reported explicitly              |
| LR-052 | Compatibility migrations shall preserve financial history                   |
| LR-053 | Cross-component contracts shall have explicit ownership                     |
| LR-054 | No circular dependency between runtime and local-runtime                    |
| LR-055 | Documentation shall distinguish proposed and verified capabilities          |

### PART IX — MIGRATION OF EXISTING IMPLEMENTATION

### 106\. Existing code migration map

The current `main.rs` shall be decomposed according to actual responsibilities.

| Existing implementation      | Proposed destination                          |
| ---------------------------- | --------------------------------------------- |
| main()                       | main.rs and bootstrap/initialise.rs           |
| serve()                      | hosting/host.rs and composition bindings      |
| Options                      | configuration/model.rs                        |
| Options::from_args()         | cli/parser.rs                                 |
| Options::mounts()            | gateway_binding/served_mounts.rs              |
| Options::members()           | profiles/effective_profile.rs                 |
| Options::store_file()        | directories/ and storage_binding/             |
| CORE_MEMBERS                 | Validated core profile configuration          |
| engine_with_gateway()        | gateway_binding/middleware_binding.rs         |
| secret_in()                  | Security binding and legacy key migration     |
| random_secret()              | Authoritative cryptographic provider          |
| default_data_dir()           | directories/resolution.rs                     |
| Tokio runtime construction   | Shared runtime construction interface         |
| api::router()                | api_binding/engine_construction.rs            |
| api::governed()              | Shared API and runtime governance integration |
| Environment mutation         | Typed configuration with compatibility bridge |
| Startup println!             | Startup report and endpoint announcement      |
| Panic-based startup failures | Structured local application errors           |

The extraction must preserve existing behaviour before strengthening it.

### 107\. Existing dependency migration

The current dependencies shall be reviewed rather than replaced indiscriminately.

```text
Current:
    vimbai_local
        ├── api
        ├── axum
        ├── chrono
        ├── serde_json
        ├── sso
        ├── vimbai_gateway
        ├── tower
        └── tokio

Target:
    vimbai_local
        ├── shared runtime interface
        ├── shared API library interface
        ├── shared gateway interface
        ├── authoritative component construction interfaces
        └── required local platform and transport dependencies
```

The final dependency list must follow actual implemented interfaces and workspace dependency policy.

Tokio or Axum may remain direct dependencies where local transport or lifecycle integration genuinely requires them. Their presence alone does not constitute duplicate runtime infrastructure.

### 108\. Implementation sequence

| Phase | Work                                                     |
| ----- | -------------------------------------------------------- |
| 1     | Complete repository and applicable ADR discovery         |
| 2     | Reconcile shared runtime and API-server design contracts |
| 3     | Establish local application ownership boundaries         |
| 4     | Document existing executable behaviour                   |
| 5     | Strengthen existing offline test execution               |
| 6     | Extract CLI parsing                                      |
| 7     | Extract typed configuration                              |
| 8     | Extract directory management                             |
| 9     | Introduce structured startup errors                      |
| 10    | Introduce validated deployment profiles                  |
| 11    | Extract gateway composition                              |
| 12    | Extract API composition                                  |
| 13    | Establish explicit application composition root          |
| 14    | Integrate shared runtime construction                    |
| 15    | Introduce installation ownership                         |
| 16    | Strengthen local key protection                          |
| 17    | Establish secure legacy secret migration                 |
| 18    | Introduce startup readiness states                       |
| 19    | Integrate graceful shutdown                              |
| 20    | Introduce operating-system lifecycle bindings            |
| 21    | Integrate device and power information                   |
| 22    | Strengthen local network security                        |
| 23    | Integrate authoritative offline security                 |
| 24    | Integrate Book and document availability                 |
| 25    | Integrate multimodal local inputs                        |
| 26    | Integrate background work                                |
| 27    | Integrate optional synchronisation                       |
| 28    | Integrate optional federation                            |
| 29    | Integrate verified backups                               |
| 30    | Integrate verified restoration                           |
| 31    | Implement installation recovery coordination             |
| 32    | Implement upgrade coordination                           |
| 33    | Implement portability coordination                       |
| 34    | Implement local diagnostics                              |
| 35    | Complete platform-specific integration                   |
| 36    | Verify local/server financial parity                     |
| 37    | Verify security and failure recovery                     |
| 38    | Verify resource-constrained operation                    |
| 39    | Complete per-component documentation                     |
| 40    | Conduct D4 design readiness assessment                   |

Implementation shall proceed dependency-first.

Where an authoritative component is not implemented, the corresponding local integration shall remain explicitly unavailable until its dependency is ready. It must not return fabricated successful results.

### PART X — PRODUCTION READINESS

### 109\. D4 design acceptance gates

### D4 verification checklist

0/19

Complete repository discovery and ADR reconciliation

Every existing source responsibility mapped

Shared runtime boundary fully specified

API-server boundary fully specified

No duplicate ledger, accounting or database engine

Published dependency contracts reconciled

Typed configuration and compatibility specified

Startup and shutdown state machines specified

Local security threat model completed

Offline authority contracts reconciled

Backup and restoration contracts completed

Power failure and recovery behaviour specified

Platform capability requirements established

Document and Book integration contracts established

Machine-readable local contracts validated

Every substantive source component documented

Test and acceptance requirements traceable

Migration sequence verified against existing behaviour

No unresolved critical architectural contradictions

Manual assessment checklist. Selecting an item does not independently verify repository implementation.

D4 shall mean that the design is sufficiently complete, reconciled and verifiable for implementation under Vimbai's established readiness framework.

It shall not mean that the application has already passed production testing.

### 110\. Production acceptance

Before the application is declared production-ready, the following must be demonstrated through actual execution:

| Area                  | Required evidence                                  |
| --------------------- | -------------------------------------------------- |
| Build                 | Successful supported-platform builds               |
| Safety                | Safe Rust requirements satisfied                   |
| Architecture          | No unauthorised dependency cycles                  |
| Financial correctness | Local and connected parity                         |
| Security              | Verified authentication and authorisation          |
| Isolation             | Book and organisation isolation                    |
| Offline operation     | Complete supported disconnected workflows          |
| Durability            | Verified committed-data persistence                |
| Recovery              | Crash and interrupted-operation recovery           |
| Concurrency           | Correct behaviour under simultaneous operations    |
| Resources             | Controlled behaviour under resource pressure       |
| Backup                | Verified consistent backups                        |
| Restoration           | Verified recovery from backups                     |
| Upgrades              | Data-preserving migration                          |
| Portability           | Authorised device transfer                         |
| Documents             | Supported local document workflows                 |
| Extensibility         | New services without local-runtime business logic  |
| Privacy               | No unauthorised outbound information               |
| Compatibility         | Existing supported installations remain functional |
| Verification          | Mandatory tests execute and pass                   |

### 111\. Architectural freeze criteria

The local-runtime architecture shall not be frozen until:

* Every responsibility has an authoritative owner.

* Existing functionality has a documented migration path.

* Shared runtime interfaces are reconciled.

* API-server integration interfaces are reconciled.

* Financial authority remains outside local-runtime.

* Security and identity interfaces are reconciled.

* Installation recovery and compatibility are specified.

* Platform limitations are documented.

* All critical design contradictions are resolved.

### PART XI — RELATIONSHIP WITH ALL PREVIOUS VIMBAI DESIGNS

### 112\. Consolidated integration matrix

The local application shall accommodate the previously discussed Vimbai components without acquiring their internal responsibilities.

| Component           | Local-runtime integration                                      |
| ------------------- | -------------------------------------------------------------- |
| Common              | Shared primitives and configuration types                      |
| Runtime             | Universal execution infrastructure                             |
| Ledger Core         | Authoritative financial posting through application operations |
| Ledger Services     | Ledger-facing operations and views                             |
| Accounting          | Continuous accounting processing                               |
| Assets              | Local asset operations                                         |
| Inventory           | Local stock operations                                         |
| Catalogue           | Product and service availability                               |
| Transport           | Local transport operations                                     |
| Costing             | Authoritative costing operations                               |
| Budgeting           | Authorised budgeting capabilities                              |
| Data                | Authoritative data operations                                  |
| Analytics           | Financial and operational analysis                             |
| Investment          | Investment operations                                          |
| Treasury            | Treasury operations                                            |
| Risk                | Risk operations                                                |
| Insurance           | Insurance operations                                           |
| Actuarial           | Authoritative actuarial calculations                           |
| Compliance          | Applicable compliance operations                               |
| Audit               | Audit evidence and audit operations                            |
| Taxation            | Applicable tax operations                                      |
| Banking             | Local banking records and optional integrations                |
| Payments            | Authorised payment-recording and POS operations                |
| Receivables         | Customer obligations                                           |
| Payables            | Supplier obligations                                           |
| Payroll             | Payroll processing                                             |
| Equity              | Equity operations                                              |
| Partnerships        | Partnership operations                                         |
| NPO                 | Nonprofit operations                                           |
| Invoicing           | Invoice lifecycle                                              |
| Workflow            | Authoritative workflow processing                              |
| Automation          | Authorised automatic operations                                |
| Intelligence        | Deterministic intelligence capabilities                        |
| Multimodal and OCR+ | Local device input and processing integration                  |
| Security            | Security enforcement                                           |
| Identity            | Local and connected identity                                   |
| RBAC                | Role-based authorisation                                       |
| ABAC                | Attribute-based authorisation                                  |
| Tenancy             | Organisation and Book isolation                                |
| Books               | Local Book lifecycle and portability                           |
| Documents           | Universal document availability                                |
| Monetisation        | Book-specific entitlement availability                         |
| Events              | Operational event delivery                                     |
| Offline Sync        | Optional replication and reconciliation                        |
| Integrations        | External service availability                                  |
| Cache               | Authoritative caching                                          |
| Alerts              | Authorised alert delivery                                      |
| Notifications       | Local notification delivery                                    |
| Webhooks            | Authorised external event delivery                             |
| Admin               | Administrative operations                                      |
| Database Adapter    | Local persistent storage                                       |
| Wire Adapter        | Canonical data exchange                                        |
| Gateway Adapter     | Shared request boundary                                        |
| API Server          | Shared application-facing API                                  |
| Worker              | Background execution contracts                                 |
| Sync Server         | Optional remote synchronisation                                |
| Store Move          | Supported storage migration                                    |

This matrix includes proposed components as well as existing components. It is an architectural integration target, not a claim that every listed crate is currently implemented.

### 113\. Adding new components

When Vimbai introduces a new domain or platform service, local-runtime should generally require only:

```text
Authoritative service registration
    ↓
Published component construction interface
    ↓
Deployment capability resolution
    ↓
Authorised API exposure
    ↓
Local availability
```

It should not require new local business algorithms, independent financial handlers or changes to the shared runtime scheduler.

The same principle applies to new Book types, document types, industries and jurisdictions.

### 114\. Final architecture

Vimbai shall maintain the following separation:

```text
rust/
├── crates/
│   ├── runtime/             # Universal execution infrastructure
│   ├── common/              # Shared primitives
│   ├── application/         # Business orchestration
│   ├── kernel/
│   │   ├── ledger-core/     # Financial posting authority
│   │   └── ledger-services/ # Ledger-facing services
│   ├── domains/             # Business responsibilities
│   ├── platform/            # Supporting capabilities
│   └── adapters/            # Infrastructure boundaries
│
└── apps/
    ├── api-server/          # Network-facing API host
    ├── local-runtime/       # Independent local installation
    ├── worker/              # Dedicated background execution host
    ├── sync-server/         # Synchronisation host
    └── store-move/          # Storage migration utility
```

The local-runtime is the application that brings these capabilities together on a device.

It is not the owner of their internal implementations.

### 115\. Expected outcome

Once the proposed architecture and its dependencies are implemented and verified, Vimbai's local-runtime should allow users to operate a complete financial and business environment independently of Vimbai's managed cloud.

Offline independence

Supported financial operations without internet access.

Local security

Authoritative identity, access control and protected information.

Resource awareness

Adaptation to available hardware, power and storage.

Data sovereignty

User-controlled storage, backup and portability.

Resilience

Recoverable installations and optional synchronisation.

Financial consistency

The same authoritative financial rules as connected Vimbai.

### 116\. Repository evidence and current completion status

The following repository resources were inspected at commit `0f033a6eac9284fe9728f39770ddc2a5fddc7828`:

| Repository resource     | Inspection status                                   |
| ----------------------- | --------------------------------------------------- |
| Local-runtime directory | Complete recursive listing                          |
| Cargo.toml              | Completely read                                     |
| main.rs                 | Completely read                                     |
| offline.rs              | Partially read                                      |
| RUNTIME-DESIGN.md       | Existence verified; introductory sections inspected |
| API-SERVER-DESIGN.md    | Existence verified; introductory sections inspected |

Outstanding work and limitations: The proposed directory structure, additional deployment profiles, CLI commands, configuration schema and platform bindings are design decisions, not existing repository features. I have not completely reread every previous design document, every applicable ADR, all repository governance files or every dependent crate during this inspection. The individual supporting documents have been specified but not separately authored. No source code has been modified, no tests have been executed, and D4 readiness has not been certified.

The central architectural decision is that `apps/local-runtime/` shall be Vimbai's independent local application host, while `crates/platform/runtime/` remains its universal execution infrastructure. Both shall use the same authoritative financial, security, storage and application components without duplication.


---

## Candidate 106: source-anchored implementation readiness

# Ownership

This file owns embedded/local installation and restore.

# Does not own

This file does not own Book permission, journal approval or settlement.

# Invariants

Observed pinned source `rust/apps/local-runtime/src/main.rs:209` (`fn default_data_dir() -> PathBuf {`): The local runtime declares a helper for selecting its default data directory.

Revision 50 source observation at 2187ba166dcc (blob 409e050551414473bef0c1d32379c5810b290451): Local runtime architecture is distinct from hosted Postgres.
Proposed readiness behavior: Validate air-gapped and target ABI boot and restore exact record/key scope independently.

Reconciliation rule: Expose selected data-directory identity and observed record availability as separate startup metadata, without treating a path choice as proof of existing data or readiness.

# Integration

```text
qualified release inputs and intended environment
   ↓
embedded/local installation and restore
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

# Testing

File-specific proposed acceptance (NotRun): Mock startup with an explicitly selected empty directory and no verified record snapshot; report selected path reference and record coverage unknown.

Proposed acceptance IDs DR07, DR10, DR12 in PROFILE-ACCEPTANCE.md. These cases are NotRun.


---

[Original pinned companion retained verbatim above.]
## Rev147: Local Runtime file-level readiness

[Acceptance and compatibility gates](../../crates/platform/runtime/RUNTIME-ACCEPTANCE-147.md): 32 previously uncovered mapped Rust targets now have colocated designs. These do not change implementation or deployment. Runtime acceptance remains NotRun.

## Rev176: Local Runtime file-level implementation readiness

The pinned map contains 729 Rust paths. This overlay adds 695 scoped colocated contracts and preserves original source and design content. [Acceptance and compatibility](LOCAL-RUNTIME-ACCEPTANCE-176.md) documents the qualified boundary; new acceptance is NotRun. Existing source and prior designs stay unchanged.

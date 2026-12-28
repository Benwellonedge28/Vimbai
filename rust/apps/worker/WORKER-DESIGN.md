Worked for 2m 19s

### VIMBAI WORKER

### Comprehensive system design and implementation specification

| Property                   | Specification                                             |
| -------------------------- | --------------------------------------------------------- |
| Repository                 | Benwellonedge28/Vimbai                                    |
| Target directory           | rust/apps/worker/                                         |
| Master design document     | WORKER-DESIGN.md                                          |
| Normative contract         | WORKER-CONTRACT.md                                        |
| Architectural layer        | Applications                                              |
| Classification             | Background workload hosting and execution coordination    |
| Implementation language    | Safe Rust                                                 |
| Target design readiness    | D4                                                        |
| Development strategy       | Expand and strengthen the existing implementation         |
| Deployment                 | Local, standalone, self-hosted, distributed and federated |
| Verified repository commit | 6775827a6a4edfdd30afdd85801a1ef8613338e4                  |

### PART I — EXISTING REPOSITORY BASELINE

### 1\. Verified directory structure

I accessed the actual Vimbai repository through the Repository Manager and obtained the recursive directory listing for `rust/apps/worker/`.

The existing application contains:

```text
rust/apps/worker/
├── Cargo.toml
├── src/
│   ├── lib.rs
│   └── main.rs
└── tests/
    ├── deployment_store.rs
    └── offline.rs
```

| Existing file             | Verified size |
| ------------------------- | ------------- |
| Cargo.toml                | 958 bytes     |
| src/lib.rs                | 28,438 bytes  |
| src/main.rs               | 2,895 bytes   |
| tests/deployment_store.rs | 3,942 bytes   |
| tests/offline.rs          | 7,757 bytes   |
| Total                     | 43,990 bytes  |

Worker is already an existing application. It shall be strengthened rather than replaced with an independent Worker V2.

The fundamental architectural principle is:

Worker shall host, coordinate and supervise background workloads without becoming another runtime, automation engine, accounting system, ledger, database, event broker or security engine.

### 2\. Existing package identity and dependencies

The actual `Cargo.toml` defines:

```toml
[package]
name = "vimbai_worker"
version.workspace = true
edition.workspace = true
license.workspace = true
authors.workspace = true
description = "The scheduled-automation worker: claims a due rule from the store the engine writes, runs it once, and records the run so a crash cannot make it run twice."

[[bin]]
name = "vimbai-worker"
path = "src/main.rs"

[dependencies]
automation = { package = "vimbai_automation", path = "../../crates/domains/automation" }
automation_hands = { package = "vimbai_automation_hands", path = "../../crates/application/automation-hands" }
common = { package = "vimbai_common", path = "../../crates/common" }
notifications = { package = "vimbai_notifications", path = "../../crates/platform/notifications" }
offline_sync = { package = "vimbai_service_offline_sync", path = "../../crates/platform/offline-sync" }
store = { package = "vimbai_store", path = "../../crates/adapters/database" }
serde_json = { workspace = true }
```

The existing identities shall remain:

* Package: `vimbai_worker`

* Executable: `vimbai-worker`

The existing application directly integrates Automation, Automation Hands, Notifications, Offline Sync, Common and Database.

These integrations provide a foundation for expansion without introducing competing implementations.

### 3\. Existing implementation

### 3.1 Existing `main.rs`

The existing executable is deliberately small. It opens the configured store, invokes the library's `tick()` function, reports results and sleeps before the next execution pass.

| Capability            | Existing implementation              |
| --------------------- | ------------------------------------ |
| Safe Rust             | #![forbid(unsafe_code)]              |
| Shared storage        | Arc<dyn store::Graph + Send + Sync>  |
| Offline storage       | store::file::FileGraph::open()       |
| Deployment storage    | store::choose::deployment_from_env() |
| Clock                 | common::clock::moment()              |
| Execution             | vimbai_worker::tick()                |
| Continuous operation  | Loop with thread sleep               |
| Single-pass operation | VIMBAI_WORKER_ONCE                   |
| Execution reporting   | Standard output                      |
| Error reporting       | Standard error                       |

### 3.2 Existing configuration

| Environment variable           | Current behaviour                             |
| ------------------------------ | --------------------------------------------- |
| VIMBAI_STORE_FILE              | Explicit file-backed storage                  |
| VIMBAI_POSTGRES_URL            | Deployment storage through database selection |
| VIMBAI_WORKER_INTERVAL_SECONDS | Interval between execution passes             |
| VIMBAI_WORKER_ONCE             | Executes one pass and exits                   |
| Default interval               | 60 seconds                                    |

The source documentation still mentions legacy Neo4j configuration, although the actual deployment selection delegates to the database adapter.

That documentation must be reconciled with the current authoritative storage policy.

### 4\. Existing scheduled automation implementation

The current Worker already understands scheduled rules containing:

```json
{
  "schedule": {
    "due_at": 1763212800,
    "repeat_seconds": 3600
  }
}
```

It also supports calendar-month recurrence:

```json
{
  "schedule": {
    "due_at": 1763212800,
    "every": "month"
  }
}
```

The current implementation provides the following functions.

| Function       | Responsibility                              |
| -------------- | ------------------------------------------- |
| run_id()       | Derives execution identity                  |
| due_key()      | Formats scheduled instant                   |
| due_at_of()    | Extracts scheduled instant                  |
| every_of()     | Extracts calendar recurrence                |
| repeat_of()    | Extracts interval recurrence                |
| is_scheduled() | Checks scheduled and enabled status         |
| claim()        | Creates or retrieves an execution record    |
| run_one()      | Executes a scheduled rule                   |
| advance()      | Updates the next scheduled instant          |
| tick_book()    | Processes scheduled rules for one Book      |
| prune_claims() | Removes expired completed request claims    |
| tick()         | Processes Books across the configured store |

The existing design accepts time as an explicit parameter in its library functions. This is a useful foundation for deterministic testing and shall be preserved.

### 5\. Existing execution identity

The current implementation constructs execution identifiers using:

```rust
pub fn run_id(rule_id: &str, due_at: f64) -> String {
    format!("run-{rule_id}-{}", due_key(due_at))
}
```

For example:

```text
run-rule-1-1763212800
```

The current claim states are:

```rust
pub enum Claim {
    Started,
    Resumed,
    AlreadyDone,
}
```

These provide basic execution identity and sequential retry protection.

However, a deterministic execution identifier alone does not establish exactly-once execution across crashes, concurrent workers or external side effects.

That distinction is critical for Vimbai's financial correctness.

### 6\. Existing execution flow

```mermaid
flowchart TD
    A[Worker tick] --> B[Prune expired request claims]
    B --> C[List Books]
    C --> D[Construct Book scope]
    D --> E[List scheduled rules]
    E --> F{Rule due and enabled?}
    F -->|No| E
    F -->|Yes| G[Claim execution]
    G --> H{Already completed?}
    H -->|Yes| I[Return already recorded]
    H -->|No| J[Automation walk_steps]
    J --> K[Automation Hands]
    K --> L[Record execution outcome]
    L --> M[Create notification]
    M --> N[Advance schedule]
```

This flow reflects the inspected source, not the proposed final architecture.

### 7\. Verified weaknesses requiring correction

| Existing finding                                                                    | Required correction                                        |
| ----------------------------------------------------------------------------------- | ---------------------------------------------------------- |
| Existing unfinished execution returns Resumed without acquiring exclusive ownership | Authoritative atomic claim and recovery ownership          |
| Resumed execution invokes the entire step walker again                              | Durable per-step outcomes and safe resumption              |
| Only completed is recognised as already done                                        | Explicit terminal, retryable and uncertain states          |
| Execution identity uses floating-point time                                         | Exact canonical occurrence identity                        |
| Fractional due times are formatted to six decimal places                            | Prevent occurrence identity collisions                     |
| Rule discovery uses list(scope, 500)                                                | Authoritative pagination or indexed due-work discovery     |
| Book discovery uses list(1000)                                                      | Scalable authorised discovery                              |
| Claim pruning uses matching(..., 500)                                               | Paginated maintenance with progress guarantees             |
| Claim retention is fixed at 86,400 seconds                                          | Shared authoritative retention policy                      |
| Request claim lifetime duplicates API Server policy according to source comments    | One authoritative idempotency contract                     |
| Book scope constructed from created_by                                              | Verified current tenancy and delegated execution authority |
| A Book processing error propagates through the entire pass                          | Book-level failure containment                             |
| Claim pruning failure prevents scheduled work from starting                         | Independent workload failure isolation                     |
| Completion, notification and schedule advancement are separate operations           | Recoverable finalisation protocol                          |
| Completed execution returns before repairing unfinished finalisation                | Reconcile schedule and notification obligations            |
| Missed recurrence periods are skipped                                               | Explicit workload-specific missed-occurrence policy        |
| Invalid recurrence may only be discovered during advancement                        | Validate before executing effects                          |
| Schedule update uses a previously read condition object                             | Version-aware updates that preserve concurrent edits       |
| Continuous execution uses a fixed sleep loop                                        | Shared runtime integration and interruptible waiting       |
| Single-pass mode logs a failed tick but can exit successfully                       | Structured exit status                                     |
| Execution results are printed directly                                              | Protected, structured operational reporting                |
| No explicit graceful shutdown                                                       | Coordinated draining and recovery                          |

### 7.1 Most serious correctness issue

The existing claim implementation contains this behaviour:

```rust
Ok(held) => {
    if text(&held, "status") == "completed" {
        return Ok((Claim::AlreadyDone, id));
    }

    Ok((Claim::Resumed, id))
}
```

An existing unfinished record is sufficient for another invocation to obtain `Resumed`.

There is no exclusive recovery ownership established in this branch.

Consider two workers:

Worker A

Creates execution recordBegins financial action

Worker B

Finds unfinished recordReceives Resumed

Potential concurrent execution of the same action

One execution record does not guarantee one financial effect.

Whether duplicate financial effects actually occur depends on the downstream action and database guarantees. The Worker code itself does not establish sufficient exclusive execution ownership.

This must be corrected before Worker can be certified for distributed financial workloads.

### 8\. Existing integration tests

The repository contains process-level tests covering:

| Test area                     | Existing specified behaviour                            |
| ----------------------------- | ------------------------------------------------------- |
| Offline file-backed execution | A due rule executes using the configured file           |
| Sequential restart            | A completed rule is not repeated                        |
| Persistence                   | Execution records remain readable after process exit    |
| Idle operation                | Future rules are not executed                           |
| Missing storage               | Worker refuses to start                                 |
| Execution identity            | Consistent rule-and-due identifiers                     |
| PostgreSQL deployment         | Worker uses the deployment store                        |
| Backend selection             | Legacy Neo4j configuration does not override PostgreSQL |

These are inspected test definitions, not newly executed results.

The existing tests provide useful regression coverage, but sequential process tests cannot establish simultaneous multi-worker safety.

The PostgreSQL integration test also returns early when `VIMBAI_TEST_POSTGRES` is unavailable. Mandatory production verification must distinguish skipped tests from passed tests.

### 9\. Verified supporting components

At the same repository commit, I inspected the directory structures of the supporting Runtime, Automation, Automation Hands and Events components.

### 9.1 Shared Runtime

```text
rust/crates/platform/runtime/
└── RUNTIME-DESIGN.md
```

The shared Runtime remains a design-only component at this commit.

Worker must therefore preserve its functional execution mechanism until the shared Runtime is implemented and verified.

### 9.2 Automation

```text
rust/crates/domains/automation/
├── AUTOMATION-DESIGN.md
├── Cargo.toml
└── src/
    ├── automations.rs
    ├── defaults.rs
    ├── engine.rs
    ├── execution.rs
    ├── handler.rs
    ├── lib.rs
    ├── task.rs
    ├── tests.rs
    └── types.rs
```

Automation already has dedicated modules for execution, tasks, handlers and engine behaviour.

Worker must not independently recreate those responsibilities.

### 9.3 Automation Hands

```text
rust/crates/application/automation-hands/
├── AUTOMATION-HANDS-DESIGN.md
├── Cargo.toml
└── src/
    ├── lib.rs
    └── standard.rs
```

Automation Hands is already integrated into Worker through `EngineActions`.

It provides the bridge between automation steps and actual application actions.

### 9.4 Events

```text
rust/crates/platform/events/
├── Cargo.toml
├── PLATFORM-EVENTS-DESIGN.md
└── src/
    ├── broker.rs
    ├── events.rs
    ├── lib.rs
    ├── realtime.rs
    └── sockets.rs
```

Worker shall consume applicable event delivery interfaces rather than implement another event broker.

### PART II — PURPOSE AND ARCHITECTURAL POSITION

### 10\. Purpose

Vimbai Worker shall become the dedicated background execution host for Vimbai.

It shall support workloads originating from authorised financial, commercial, administrative, operational and infrastructure services.

It shall operate across:

* Offline personal devices.

* Household and community installations.

* Small businesses.

* Large enterprises.

* Financial institutions.

* Governments.

* International organisations.

* Self-hosted infrastructure.

* Distributed and federated installations.

These are supported deployment environments, not separate industry-specific implementations.

Adding a new domain, Book type, automation action or background workload should not require rewriting Worker.

### 11\. Fundamental guarantees

| Guarantee      | Required behaviour                                                  |
| -------------- | ------------------------------------------------------------------- |
| Atomicity      | Authoritative state transitions remain atomic where required        |
| Consistency    | Execution respects applicable domain invariants                     |
| Isolation      | Concurrent workloads cannot corrupt one another                     |
| Durability     | Accepted durable work survives supported failures                   |
| Idempotency    | Retried work does not duplicate authoritative effects               |
| Determinism    | Equivalent authoritative inputs produce equivalent decisions        |
| Traceability   | Every execution remains attributable                                |
| Recoverability | Interrupted workloads can safely resume                             |
| Concurrency    | Independent workloads can execute simultaneously                    |
| Security       | Background execution never bypasses authorisation                   |
| Privacy        | Workload processing protects sensitive information                  |
| Resilience     | Individual workload failures are contained                          |
| Scalability    | No arbitrary hardcoded business-volume ceilings                     |
| Sovereignty    | Supported local execution requires no central Vimbai infrastructure |
| Extensibility  | New workloads use published registration contracts                  |
| Verifiability  | Execution outcomes can be independently checked                     |

### 12\. Authoritative responsibility boundaries

| Component                     | Authoritative responsibility                               | Worker responsibility                 |
| ----------------------------- | ---------------------------------------------------------- | ------------------------------------- |
| common/                       | Shared types, identifiers, Money and time                  | Consume authoritative primitives      |
| runtime/                      | Scheduling, execution, concurrency and resource governance | Host runtime workloads                |
| application/                  | Use cases and business orchestration                       | Invoke authorised operations          |
| application/automation-hands/ | Automation action adapters                                 | Bind registered actions               |
| domains/automation/           | Automation rules, triggers and execution semantics         | Host automation execution             |
| domains/workflow/             | Business workflow definitions and transitions              | Execute authorised workflow work      |
| kernel/ledger-core/           | Authoritative financial recording                          | Never duplicate or bypass             |
| kernel/ledger-services/       | Ledger queries and services                                | Host approved workloads indirectly    |
| domains/accounting/           | Accounting recognition and treatment                       | Invoke approved operations            |
| domains/security/             | Security policy and zero-trust decisions                   | Enforce execution decisions           |
| platform/identity/            | Identity and credentials                                   | Authenticate service identity         |
| platform/tenancy/             | Organisation and Book authority                            | Bind verified execution scope         |
| platform/access-control/      | RBAC and ABAC decisions                                    | Consume authoritative decisions       |
| adapters/database/            | Physical persistence and transactions                      | Bind durable execution storage        |
| platform/events/              | Event publication and delivery                             | Host event-driven consumers           |
| platform/offline-sync/        | Replication and reconciliation                             | Host approved synchronisation tasks   |
| platform/documents/           | Document lifecycle and content                             | Host document workloads               |
| domains/multimodal/           | OCR+ and multimodal processing                             | Host processing workloads             |
| platform/notifications/       | Notification generation and delivery                       | Host authorised notification work     |
| platform/cache/               | Cache management                                           | Host cache maintenance                |
| platform/integrations/        | External provider communication                            | Host authorised integration tasks     |
| platform/admin/               | Administrative operations                                  | Expose protected worker controls      |
| apps/api-server/              | General API hosting                                        | Coordinate asynchronous operations    |
| apps/local-runtime/           | Local application hosting                                  | Coordinate local background execution |
| apps/sync-server/             | Network synchronisation hosting                            | Coordinate background replication     |
| apps/store-move/              | Storage migration                                          | Participate in controlled barriers    |

### 13\. Architectural position

Scheduled rules

Application commands

Platform events

Maintenance requests

Recovery operations

Local background work

apps/worker/

Hosting · Admission · Workload binding · Lifecycle · Supervision · Operational coordination

Shared Runtime

Scheduling · Concurrency · Resources · Cancellation · Execution ownership

Application and Automation Hands

Authoritative domain services

Security and tenancy

Platform services

Authoritative financial and persistence infrastructure

Ledger Core · Database adapter · Durable execution evidence

### 14\. Worker versus Runtime versus Automation

| Capability                  | Worker                | Runtime                  | Automation                         |
| --------------------------- | --------------------- | ------------------------ | ---------------------------------- |
| Process startup             | Owns                  | Supplies interfaces      | —                                  |
| Workload hosting            | Owns                  | Supports                 | Supplies workload                  |
| Generic scheduling          | Binds                 | Owns                     | Supplies trigger semantics         |
| Business automation rules   | Consumes              | —                        | Owns                               |
| Automation step semantics   | Consumes              | Executes workload        | Owns                               |
| Generic execution ownership | Binds                 | Owns with persistence    | Consumes                           |
| Thread and task management  | Binds                 | Owns                     | —                                  |
| Resource allocation         | Declares requirements | Owns                     | Declares requirements              |
| Cancellation                | Coordinates           | Owns execution mechanism | Owns business consequences         |
| Recovery                    | Coordinates           | Owns execution recovery  | Owns automation recovery semantics |
| Financial actions           | Delegates             | Hosts execution          | Delegates through application      |
| Process shutdown            | Owns                  | Supports                 | Supplies completion state          |

Worker is an application host, not a second Runtime.

### 15\. Execution modes

| Mode         | Purpose                                             |
| ------------ | --------------------------------------------------- |
| Single pass  | Execute one bounded discovery and execution cycle   |
| Continuous   | Remain available for background work                |
| Scheduled    | Execute eligible scheduled occurrences              |
| Event-driven | Respond to authorised platform events               |
| On-demand    | Execute an explicitly submitted workload            |
| Recovery     | Reconcile interrupted work                          |
| Maintenance  | Perform authorised maintenance operations           |
| Embedded     | Support local application hosting where appropriate |
| Distributed  | Participate in shared execution infrastructure      |
| Federated    | Host explicitly authorised inter-installation work  |

These modes shall reuse common execution contracts rather than create independent engines.

### PART III — COMPREHENSIVE EXPANDED DIRECTORY STRUCTURE

### 16\. Root directory

The following is the proposed target architecture, expanding the existing application.

```text
rust/apps/worker/
├── AGENTS.md
├── Cargo.toml
├── README.md
├── CHANGELOG.md
├── WORKER-DESIGN.md
├── WORKER-CONTRACT.md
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

### 17\. Complete source architecture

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
├── registry/
├── discovery/
├── admission/
├── scheduling_binding/
├── execution/
├── ownership_binding/
├── occurrence_binding/
├── checkpoint_binding/
├── finalisation/
├── automation_binding/
├── workflow_binding/
├── application_binding/
├── workloads/
├── events_binding/
├── runtime_binding/
├── storage_binding/
├── identity_binding/
├── security_binding/
├── access_control_binding/
├── tenancy_binding/
├── book_binding/
├── idempotency_binding/
├── concurrency_binding/
├── transaction_binding/
├── notification_binding/
├── integration_binding/
├── offline/
├── distributed/
├── federation_binding/
├── coordination/
├── resources/
├── resilience/
├── recovery/
├── maintenance/
├── health/
├── administration/
├── observability/
├── compatibility/
├── diagnostics/
└── errors/
```

These are proposed logical boundaries. Modules should be consolidated when separate files would introduce unnecessary fragmentation.

No empty placeholder modules shall be introduced merely to satisfy the directory tree.

### 18\. Foundation

```text
foundation/
├── mod.rs
├── worker_identity.rs
├── instance_context.rs
├── worker_state.rs
├── hosting_mode.rs
├── workload_reference.rs
├── execution_reference.rs
├── attempt_reference.rs
├── operation_context.rs
├── capability_reference.rs
└── version.rs
```

Foundation shall define Worker-specific hosting concepts.

Generic identifiers, time representations, Money, cryptographic primitives and authoritative execution types shall remain in their respective components.

### 19\. CLI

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
    ├── run.rs
    ├── run_once.rs
    ├── check_config.rs
    ├── capabilities.rs
    ├── status.rs
    └── diagnostics.rs
```

Proposed commands:

```bash
vimbai-worker run
vimbai-worker run-once
vimbai-worker check-config
vimbai-worker capabilities
vimbai-worker diagnostics
```

The existing environment-based invocation shall remain compatible.

```bash
VIMBAI_WORKER_ONCE=1 vimbai-worker
```

Single-pass execution must return an accurate exit status when processing fails.

### 20\. Configuration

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
├── execution/
│   ├── mod.rs
│   ├── hosting_mode.rs
│   ├── polling_policy.rs
│   ├── workload_selection.rs
│   └── execution_policy.rs
│
├── storage/
│   ├── mod.rs
│   ├── backend_reference.rs
│   └── durability_policy.rs
│
├── security/
│   ├── mod.rs
│   ├── service_identity.rs
│   ├── credential_reference.rs
│   └── authority_policy.rs
│
└── operation/
    ├── mod.rs
    ├── resource_policy.rs
    ├── recovery_policy.rs
    ├── shutdown_policy.rs
    └── observability_policy.rs
```

Configuration shall be typed and validated before execution begins.

Malformed configuration must not silently produce unsafe execution behaviour.

### 21\. Bootstrap

```text
bootstrap/
├── mod.rs
├── initialise.rs
├── composition.rs
├── dependencies.rs
├── configuration_binding.rs
├── storage_initialisation.rs
├── identity_initialisation.rs
├── security_initialisation.rs
├── runtime_initialisation.rs
├── workload_initialisation.rs
├── recovery_initialisation.rs
├── readiness_validation.rs
└── startup_report.rs
```

Bootstrap shall assemble only the dependencies required by enabled workloads.

For example, a local Worker performing depreciation should not require an external notification provider, cloud storage service or internet connection.

### 22\. Lifecycle

```text
lifecycle/
├── mod.rs
├── startup.rs
├── readiness.rs
├── running.rs
├── idle.rs
├── degraded.rs
├── paused.rs
├── draining.rs
├── shutdown.rs
├── restart.rs
├── signal_binding.rs
├── cancellation_binding.rs
└── termination_report.rs
```

Worker shall support controlled startup, operation, degradation and shutdown.

Pausing Worker shall not delete pending workloads or alter committed financial history.

### 23\. Hosting

```text
hosting/
├── mod.rs
├── host.rs
├── host_context.rs
├── host_capabilities.rs
├── service_composition.rs
│
├── continuous/
│   ├── mod.rs
│   ├── host.rs
│   ├── wake_binding.rs
│   └── shutdown.rs
│
├── single_pass/
│   ├── mod.rs
│   ├── host.rs
│   ├── completion.rs
│   └── exit_mapping.rs
│
├── embedded/
│   ├── mod.rs
│   ├── local_host.rs
│   └── lifecycle_binding.rs
│
└── supervised/
    ├── mod.rs
    ├── process_host.rs
    ├── supervisor_binding.rs
    └── readiness_binding.rs
```

Hosting concerns the application process and its relationship with the shared Runtime.

It must not implement another generic execution engine.

### 24\. Workload registry

```text
registry/
├── mod.rs
├── manifest_binding.rs
├── workload_descriptor.rs
├── capability_registry.rs
├── handler_binding.rs
├── dependency_binding.rs
├── eligibility.rs
├── compatibility.rs
├── registration_validation.rs
└── registry_report.rs
```

A workload shall be registered through an authoritative descriptor.

Conceptually:

```text
WorkloadDescriptor
├── workload_type_reference
├── authoritative_operation_reference
├── contract_version
├── required_capabilities
├── scope_requirements
├── authority_requirements
├── resource_requirements
├── execution_characteristics
├── recovery_contract_reference
└── compatibility_reference
```

Worker shall not maintain a manually duplicated catalogue of every business operation.

### 25\. Workload discovery

```text
discovery/
├── mod.rs
├── discovery_context.rs
├── discovery_binding.rs
├── eligibility_binding.rs
├── continuation_binding.rs
│
├── scheduled/
│   ├── mod.rs
│   ├── due_work_binding.rs
│   └── occurrence_binding.rs
│
├── event_driven/
│   ├── mod.rs
│   ├── event_consumer_binding.rs
│   └── delivery_binding.rs
│
├── submitted/
│   ├── mod.rs
│   ├── pending_work_binding.rs
│   └── submission_binding.rs
│
└── recovery/
    ├── mod.rs
    ├── interrupted_work_binding.rs
    └── uncertain_work_binding.rs
```

The existing fixed-size Book and rule scans shall evolve into authoritative, paginated or indexed workload discovery.

Worker shall not implement a separate database query engine.

### 26\. Admission

```text
admission/
├── mod.rs
├── admission_context.rs
├── workload_admission.rs
├── authority_binding.rs
├── capability_binding.rs
├── dependency_binding.rs
├── resource_binding.rs
├── tenant_binding.rs
├── maintenance_binding.rs
├── deferral.rs
└── refusal.rs
```

A workload being due does not automatically mean it is authorised, safe or executable.

Admission shall consider applicable authority, dependencies, resource availability and maintenance restrictions.

### 27\. Scheduling binding

```text
scheduling_binding/
├── mod.rs
├── scheduler_binding.rs
├── schedule_reference.rs
├── clock_binding.rs
├── wake_binding.rs
├── recurrence_binding.rs
├── calendar_binding.rs
├── timezone_binding.rs
├── missed_occurrence_binding.rs
├── schedule_revision_binding.rs
└── schedule_update_binding.rs
```

Generic scheduling shall belong to Runtime.

Business recurrence semantics shall remain with Automation or the applicable domain.

Worker shall not implement another calendar library or scheduling engine.

### 28\. Execution hosting

```text
execution/
├── mod.rs
├── execution_context.rs
├── execution_binding.rs
├── dispatch.rs
├── outcome_binding.rs
│
├── preparation/
│   ├── mod.rs
│   ├── input_binding.rs
│   ├── authority_validation.rs
│   ├── dependency_validation.rs
│   └── readiness.rs
│
├── active/
│   ├── mod.rs
│   ├── execution_handle.rs
│   ├── progress_binding.rs
│   ├── heartbeat_binding.rs
│   ├── cancellation_binding.rs
│   └── deadline_binding.rs
│
└── completion/
    ├── mod.rs
    ├── result_binding.rs
    ├── completion_binding.rs
    ├── failure_binding.rs
    └── evidence_binding.rs
```

Execution hosting shall invoke authoritative handlers and communicate their outcomes.

It shall not implement the business algorithms performed by those handlers.

### 29\. Execution ownership binding

```text
ownership_binding/
├── mod.rs
├── claim_binding.rs
├── claim_result.rs
├── lease_binding.rs
├── renewal_binding.rs
├── fencing_binding.rs
├── ownership_validation.rs
├── takeover_binding.rs
├── release_binding.rs
└── ownership_loss.rs
```

This subsystem addresses the existing unsafe assumption that an unfinished execution can simply be resumed.

Atomic ownership, leases and fencing shall be provided by Runtime and authoritative persistence interfaces.

Worker shall bind and enforce those guarantees.

### 30\. Occurrence binding

```text
occurrence_binding/
├── mod.rs
├── occurrence_reference.rs
├── occurrence_identity.rs
├── schedule_revision.rs
├── canonical_time_binding.rs
├── legacy_identity_binding.rs
├── duplicate_binding.rs
└── occurrence_status.rs
```

An occurrence represents one logical instance of scheduled or submitted work.

Multiple execution attempts may belong to the same occurrence.

The occurrence identity must remain stable across retries and restarts.

### 31\. Checkpoint binding

```text
checkpoint_binding/
├── mod.rs
├── checkpoint_reference.rs
├── checkpoint_binding.rs
├── progress_binding.rs
├── step_checkpoint_binding.rs
├── effect_reference_binding.rs
├── continuation_binding.rs
├── checkpoint_validation.rs
└── recovery_binding.rs
```

Worker shall consume durable checkpoints from Runtime, Automation and authoritative application operations.

It must not create an independent workflow checkpoint model.

### 32\. Finalisation

```text
finalisation/
├── mod.rs
├── finalisation_context.rs
├── outcome_reconciliation.rs
├── completion_binding.rs
├── schedule_advancement_binding.rs
├── notification_obligation_binding.rs
├── event_obligation_binding.rs
├── evidence_binding.rs
├── interrupted_finalisation.rs
└── completion_report.rs
```

This is an important expansion of the existing implementation.

Financial completion, execution recording, notification delivery and schedule advancement must remain distinguishable.

An unsuccessful notification must not cause an already committed financial action to be repeated.

### 33\. Automation binding

```text
automation_binding/
├── mod.rs
├── service_binding.rs
├── rule_reference.rs
├── rule_revision.rs
├── trigger_binding.rs
├── condition_binding.rs
├── execution_binding.rs
├── step_binding.rs
├── action_binding.rs
├── dependency_binding.rs
├── delegated_authority.rs
├── outcome_binding.rs
└── recovery_binding.rs
```

The existing `walk_steps()` and `EngineActions` integrations shall be preserved through appropriate compatibility boundaries.

Automation owns rule interpretation and step semantics.

Automation Hands owns the application action adapters.

Worker owns hosting.

### 34\. Workflow binding

```text
workflow_binding/
├── mod.rs
├── workflow_reference.rs
├── transition_binding.rs
├── task_binding.rs
├── dependency_binding.rs
├── approval_binding.rs
├── waiting_binding.rs
├── escalation_binding.rs
├── completion_binding.rs
└── recovery_binding.rs
```

Worker shall execute authorised workflow workloads without implementing another workflow engine.

An approval-required workflow must remain waiting until authoritative approval is obtained.

### 35\. Application binding

```text
application_binding/
├── mod.rs
├── application_context.rs
├── operation_registry_binding.rs
├── use_case_binding.rs
├── command_binding.rs
├── query_binding.rs
├── execution_context_binding.rs
├── result_binding.rs
├── cancellation_binding.rs
└── readiness.rs
```

Background operations and interactive operations shall use the same authoritative application use cases.

For example, scheduled depreciation and manually initiated depreciation must not use competing accounting implementations.

### PART IV — UNIVERSAL WORKLOAD HOSTING

### 36\. Workload architecture

Worker shall support every applicable Vimbai domain through registered workload interfaces.

```text
workloads/
├── mod.rs
├── descriptor_binding.rs
├── registration.rs
├── dispatch.rs
├── classification.rs
│
├── financial/
├── commercial/
├── organisational/
├── documents/
├── intelligence/
├── platform/
├── infrastructure/
└── extensibility/
```

The following directories describe potential hosting adapters, not new business implementations.

Where generic workload registration is sufficient, individual adapters shall not be created unnecessarily.

### 37\. Financial workloads

```text
workloads/financial/
├── mod.rs
│
├── accounting/
│   ├── mod.rs
│   ├── recurring_entries_binding.rs
│   ├── accrual_binding.rs
│   ├── prepayment_binding.rs
│   ├── adjustment_binding.rs
│   ├── reconciliation_binding.rs
│   └── period_end_binding.rs
│
├── assets/
│   ├── mod.rs
│   ├── depreciation_binding.rs
│   ├── amortisation_binding.rs
│   ├── impairment_binding.rs
│   └── valuation_binding.rs
│
├── liabilities/
│   ├── mod.rs
│   ├── obligation_binding.rs
│   ├── interest_binding.rs
│   └── maturity_binding.rs
│
├── treasury/
│   ├── mod.rs
│   ├── cash_position_binding.rs
│   ├── liquidity_binding.rs
│   ├── debt_schedule_binding.rs
│   └── exposure_binding.rs
│
├── investment/
│   ├── mod.rs
│   ├── valuation_binding.rs
│   ├── income_binding.rs
│   └── portfolio_binding.rs
│
├── banking/
│   ├── mod.rs
│   ├── statement_binding.rs
│   └── reconciliation_binding.rs
│
├── receivables/
│   ├── mod.rs
│   ├── ageing_binding.rs
│   ├── allocation_binding.rs
│   └── reconciliation_binding.rs
│
├── payables/
│   ├── mod.rs
│   ├── ageing_binding.rs
│   ├── obligation_binding.rs
│   └── reconciliation_binding.rs
│
├── equity/
│   ├── mod.rs
│   └── equity_operation_binding.rs
│
├── ownership/
│   ├── mod.rs
│   └── ownership_operation_binding.rs
│
├── budgeting/
│   ├── mod.rs
│   ├── budget_processing_binding.rs
│   ├── forecast_binding.rs
│   └── variance_binding.rs
│
├── costing/
│   ├── mod.rs
│   ├── allocation_binding.rs
│   ├── cost_processing_binding.rs
│   └── variance_binding.rs
│
├── taxation/
│   ├── mod.rs
│   ├── calculation_binding.rs
│   ├── return_preparation_binding.rs
│   └── reconciliation_binding.rs
│
├── payroll/
│   ├── mod.rs
│   ├── payroll_preparation_binding.rs
│   ├── deduction_binding.rs
│   └── reconciliation_binding.rs
│
├── insurance/
│   ├── mod.rs
│   ├── premium_binding.rs
│   ├── claim_processing_binding.rs
│   └── reserve_binding.rs
│
├── pensions/
│   ├── mod.rs
│   ├── contribution_binding.rs
│   ├── benefit_binding.rs
│   └── valuation_binding.rs
│
├── actuarial/
│   ├── mod.rs
│   ├── model_execution_binding.rs
│   ├── assumption_reference.rs
│   ├── valuation_binding.rs
│   └── sensitivity_binding.rs
│
├── risk/
│   ├── mod.rs
│   ├── assessment_binding.rs
│   └── scenario_binding.rs
│
├── consolidation/
│   ├── mod.rs
│   ├── consolidation_binding.rs
│   └── reconciliation_binding.rs
│
└── reporting/
    ├── mod.rs
    ├── report_generation_binding.rs
    ├── statement_binding.rs
    ├── projection_binding.rs
    └── publication_binding.rs
```

All financial workloads shall invoke authoritative financial services.

Worker shall not contain depreciation formulas, actuarial models, tax calculations, financial mathematics, journal construction rules or accounting recognition logic.

### 38\. Commercial and operational workloads

```text
workloads/commercial/
├── mod.rs
│
├── invoicing/
│   ├── mod.rs
│   ├── recurring_invoice_binding.rs
│   └── document_generation_binding.rs
│
├── catalogue/
│   ├── mod.rs
│   ├── catalogue_processing_binding.rs
│   └── revision_binding.rs
│
├── inventory/
│   ├── mod.rs
│   ├── stock_processing_binding.rs
│   ├── valuation_binding.rs
│   ├── reconciliation_binding.rs
│   └── expiry_processing_binding.rs
│
├── procurement/
│   ├── mod.rs
│   └── procurement_operation_binding.rs
│
├── sales/
│   ├── mod.rs
│   └── sales_operation_binding.rs
│
├── manufacturing/
│   ├── mod.rs
│   ├── production_processing_binding.rs
│   └── production_cost_binding.rs
│
├── transport/
│   ├── mod.rs
│   ├── trip_processing_binding.rs
│   ├── fleet_operation_binding.rs
│   ├── fare_reconciliation_binding.rs
│   └── maintenance_work_binding.rs
│
├── logistics/
│   ├── mod.rs
│   ├── shipment_processing_binding.rs
│   └── delivery_reconciliation_binding.rs
│
├── contracts/
│   ├── mod.rs
│   └── obligation_processing_binding.rs
│
├── projects/
│   ├── mod.rs
│   └── project_processing_binding.rs
│
└── environmental/
    ├── mod.rs
    └── environmental_processing_binding.rs
```

A new commercial capability shall be registered through the applicable application contract.

Worker shall not need industry-specific branches for transport operators, retailers, manufacturers or other organisations.

### 39\. Organisational workloads

```text
workloads/organisational/
├── mod.rs
├── organisation_operation_binding.rs
├── governance_binding.rs
├── membership_binding.rs
├── human_resources_binding.rs
├── partnership_binding.rs
├── nonprofit_binding.rs
├── community_binding.rs
├── compliance_binding.rs
├── audit_binding.rs
└── administrative_binding.rs
```

These workloads shall operate under authoritative organisation and Book scope.

Worker shall not create an independent organisation management system.

### 40\. Documents and content

```text
workloads/documents/
├── mod.rs
│
├── processing/
│   ├── mod.rs
│   ├── ingestion_binding.rs
│   ├── validation_binding.rs
│   ├── generation_binding.rs
│   ├── rendering_binding.rs
│   └── conversion_binding.rs
│
├── recognition/
│   ├── mod.rs
│   ├── ocr_binding.rs
│   ├── multimodal_binding.rs
│   └── extraction_binding.rs
│
├── content/
│   ├── mod.rs
│   ├── integrity_verification_binding.rs
│   ├── indexing_binding.rs
│   └── content_transfer_binding.rs
│
└── lifecycle/
    ├── mod.rs
    ├── publication_binding.rs
    ├── retention_binding.rs
    ├── archival_binding.rs
    └── authorised_disposal_binding.rs
```

Worker shall support background processing of invoices, receipts, contracts, payroll documents, financial statements, inventory documents, transport manifests, insurance documents and all other supported document families.

Document types must not be hardcoded into Worker.

OCR+, multimodal recognition and document extraction remain owned by their authoritative components.

### 41\. Intelligence workloads

```text
workloads/intelligence/
├── mod.rs
├── deterministic_analysis_binding.rs
├── classification_binding.rs
├── reconciliation_assistance_binding.rs
├── model_execution_binding.rs
├── inference_binding.rs
├── provenance_binding.rs
└── result_binding.rs
```

Worker may host deterministic intelligence and authorised AI workloads.

It shall not independently implement an intelligence engine or require external AI services for ordinary financial operations.

Analytical results must not automatically become committed financial facts.

### 42\. Platform workloads

```text
workloads/platform/
├── mod.rs
│
├── synchronisation/
│   ├── mod.rs
│   ├── replication_binding.rs
│   ├── reconciliation_binding.rs
│   └── snapshot_binding.rs
│
├── events/
│   ├── mod.rs
│   ├── delivery_binding.rs
│   ├── consumer_binding.rs
│   └── replay_binding.rs
│
├── notifications/
│   ├── mod.rs
│   ├── delivery_binding.rs
│   └── retry_binding.rs
│
├── integrations/
│   ├── mod.rs
│   ├── exchange_binding.rs
│   ├── import_binding.rs
│   ├── export_binding.rs
│   └── reconciliation_binding.rs
│
├── cache/
│   ├── mod.rs
│   ├── invalidation_binding.rs
│   └── maintenance_binding.rs
│
├── identity/
│   ├── mod.rs
│   └── maintenance_binding.rs
│
└── books/
    ├── mod.rs
    ├── lifecycle_binding.rs
    └── portability_binding.rs
```

These are hosting adapters over authoritative platform services.

### 43\. Infrastructure workloads

```text
workloads/infrastructure/
├── mod.rs
│
├── persistence/
│   ├── mod.rs
│   ├── maintenance_binding.rs
│   ├── verification_binding.rs
│   └── integrity_binding.rs
│
├── backup/
│   ├── mod.rs
│   ├── backup_binding.rs
│   ├── verification_binding.rs
│   └── restoration_binding.rs
│
├── migration/
│   ├── mod.rs
│   ├── migration_binding.rs
│   ├── validation_binding.rs
│   └── cutover_binding.rs
│
└── housekeeping/
    ├── mod.rs
    ├── retention_binding.rs
    ├── temporary_resource_binding.rs
    ├── idempotency_retention_binding.rs
    └── cleanup_binding.rs
```

Worker may host maintenance workloads but shall not implement database backup algorithms, physical migrations or independent retention policies.

### 44\. Extensibility

```text
workloads/extensibility/
├── mod.rs
├── workload_registration.rs
├── contract_validation.rs
├── capability_validation.rs
├── dependency_validation.rs
├── version_binding.rs
├── isolation_binding.rs
└── compatibility.rs
```

Adding a new workload shall require:

* An authoritative operation.

* A published workload contract.

* A registered handler.

* Defined security and scope requirements.

* Defined resource requirements.

* Defined idempotency and recovery semantics.

* Verification evidence.

Arbitrary executable code supplied by a user must not automatically become trusted Worker code.

### PART V — SHARED COMPONENT INTEGRATIONS

### 45\. Events binding

```text
events_binding/
├── mod.rs
├── event_reference.rs
├── consumer_registration.rs
├── delivery_binding.rs
├── acknowledgement_binding.rs
├── replay_binding.rs
├── outbox_binding.rs
├── inbox_binding.rs
├── completion_event.rs
├── failure_event.rs
└── recovery_event.rs
```

Events owns delivery semantics.

Worker shall host authorised event consumers and producers without creating another broker.

### 46\. Runtime binding

```text
runtime_binding/
├── mod.rs
├── runtime_context.rs
├── bootstrap_binding.rs
├── workload_registration.rs
├── scheduler_binding.rs
├── executor_binding.rs
├── ownership_binding.rs
├── concurrency_binding.rs
├── cancellation_binding.rs
├── deadline_binding.rs
├── resource_binding.rs
├── supervision_binding.rs
├── recovery_binding.rs
└── shutdown_binding.rs
```

The existing synchronous execution loop shall remain functional during the transition to the shared Runtime.

No dependency on a nonexistent Runtime API shall be introduced.

### 47\. Storage binding

```text
storage_binding/
├── mod.rs
├── store_reference.rs
├── backend_selection.rs
├── capability_binding.rs
├── connection_binding.rs
├── transaction_binding.rs
├── durable_execution_binding.rs
├── checkpoint_binding.rs
├── ownership_binding.rs
├── retention_binding.rs
├── readiness.rs
└── shutdown.rs
```

Worker shall use the same authoritative storage infrastructure as other Vimbai applications.

It must not maintain a separate private financial database or uncoordinated job store.

### 48\. Identity binding

```text
identity_binding/
├── mod.rs
├── service_identity.rs
├── installation_identity.rs
├── worker_instance_identity.rs
├── credential_reference.rs
├── principal_binding.rs
├── delegated_identity.rs
├── revocation_binding.rs
└── identity_evidence.rs
```

A Worker instance is an execution principal, not an unrestricted substitute for a human user.

### 49\. Security binding

```text
security_binding/
├── mod.rs
├── execution_security_context.rs
├── zero_trust_binding.rs
├── operation_authorisation.rs
├── delegated_authority.rs
├── obligation_binding.rs
├── approval_binding.rs
├── revocation_binding.rs
├── classification_binding.rs
├── financial_security_binding.rs
├── key_reference.rs
├── quarantine_binding.rs
├── incident_binding.rs
└── security_evidence.rs
```

Background execution must receive the same applicable security protections as interactive execution.

### 50\. Access-control binding

```text
access_control_binding/
├── mod.rs
├── role_binding.rs
├── attribute_binding.rs
├── permission_binding.rs
├── execution_scope.rs
├── delegation_binding.rs
├── decision_binding.rs
└── refusal.rs
```

Worker shall not independently define role hierarchies or attribute-based policies.

### 51\. Tenancy binding

```text
tenancy_binding/
├── mod.rs
├── organisation_context.rs
├── book_context.rs
├── membership_binding.rs
├── authority_binding.rs
├── isolation_binding.rs
├── partition_binding.rs
└── authority_transition.rs
```

The current construction of `BookScope` from the Book's creator shall be replaced with authoritative current execution context.

A historical creator is not automatically the current authorised owner or execution principal.

### 52\. Book binding

```text
book_binding/
├── mod.rs
├── book_reference.rs
├── book_discovery_binding.rs
├── book_capability_binding.rs
├── book_authority_binding.rs
├── book_lifecycle_binding.rs
├── book_configuration_binding.rs
├── book_calendar_binding.rs
└── book_availability.rs
```

Worker shall support existing and future Book types through authoritative capabilities.

Adding another Book type must not require rewriting the Worker application.

### 53\. Idempotency binding

```text
idempotency_binding/
├── mod.rs
├── operation_identity.rs
├── occurrence_identity.rs
├── attempt_identity.rs
├── effect_identity.rs
├── duplicate_binding.rs
├── conflicting_identity_binding.rs
├── retention_policy_binding.rs
├── uncertain_outcome_binding.rs
└── reconciliation_binding.rs
```

The existing request-claim pruning functionality shall migrate to the authoritative idempotency retention interface.

Worker shall host the cleanup operation rather than define its retention semantics.

### 54\. Concurrency binding

```text
concurrency_binding/
├── mod.rs
├── execution_ownership.rs
├── parallel_execution_binding.rs
├── dependency_order_binding.rs
├── resource_conflict_binding.rs
├── version_validation_binding.rs
├── fencing_binding.rs
├── cancellation_binding.rs
└── contention_report.rs
```

Generic concurrency belongs to Runtime and Database.

Financial concurrency rules belong to authoritative financial components.

Worker shall integrate both.

### 55\. Transaction binding

```text
transaction_binding/
├── mod.rs
├── transaction_context.rs
├── atomic_operation_binding.rs
├── durable_intent_binding.rs
├── effect_commitment_binding.rs
├── completion_binding.rs
├── uncertain_commit_binding.rs
├── compensation_binding.rs
└── reconciliation_binding.rs
```

Worker shall not implement another transaction manager.

It shall preserve the transaction boundaries established by authoritative application operations and storage interfaces.

### 56\. Notification binding

```text
notification_binding/
├── mod.rs
├── notification_reference.rs
├── completion_binding.rs
├── failure_binding.rs
├── recipient_authority_binding.rs
├── delivery_obligation.rs
├── duplicate_prevention_binding.rs
└── delivery_reconciliation.rs
```

The existing direct notification creation shall be reconciled with authoritative event and notification contracts.

Notification failure must not change the truth of a committed financial outcome.

### 57\. Integration binding

```text
integration_binding/
├── mod.rs
├── provider_reference.rs
├── provider_capabilities.rs
├── request_binding.rs
├── response_binding.rs
├── external_effect_reference.rs
├── retry_binding.rs
├── uncertain_outcome_binding.rs
└── reconciliation_binding.rs
```

Worker shall not independently implement payment processors, banking connectors or provider-specific integrations.

Vimbai's financial background workloads must not introduce custody or transmission of user funds as an implicit capability.

### PART VI — EXECUTION CORRECTNESS

### 58\. Execution lifecycle

The proposed authoritative execution lifecycle shall distinguish logical occurrences from individual execution attempts.

```mermaid
stateDiagram-v2
    [*] --> Pending
    Pending --> Waiting
    Waiting --> Pending
    Pending --> Claimed
    Claimed --> Running
    Running --> Checkpointed
    Checkpointed --> Running
    Running --> Finalising
    Running --> Retryable
    Running --> Uncertain
    Running --> Failed
    Running --> Cancelled
    Retryable --> Pending
    Uncertain --> Reconciling
    Reconciling --> Finalising
    Reconciling --> Pending
    Reconciling --> Failed
    Finalising --> Completed
    Completed --> [*]
    Failed --> [*]
    Cancelled --> [*]
```

These states are proposed conceptual states. Their final representation shall be reconciled with Runtime and Automation rather than independently persisted by Worker.

### 59\. Occurrence, attempt and effect identity

Three identities must remain distinct.

| Identity            | Meaning                                                 |
| ------------------- | ------------------------------------------------------- |
| Occurrence identity | One logical scheduled or submitted operation            |
| Attempt identity    | One attempt to execute that occurrence                  |
| Effect identity     | One authoritative side effect produced by the operation |

For example:

```text
Occurrence: Monthly depreciation for Book A, November 2026

Attempt 1:
    Worker A
    Interrupted after financial commitment

Attempt 2:
    Worker B
    Reconciles the original commitment
    Completes outstanding finalisation

Financial effect:
    One authoritative depreciation posting
```

The attempt identity may change.

The logical financial effect identity must remain stable.

### 60\. Exact occurrence identity

The existing floating-point timestamp representation should be replaced internally by an exact canonical time representation.

The proposed occurrence identity shall incorporate the applicable:

* Installation namespace.

* Organisation and Book scope.

* Workload or rule identity.

* Logical scheduled occurrence.

* Schedule generation or revision semantics.

Rule revisions must not accidentally create a second occurrence for an already executed logical operation.

The existing `run-{rule_id}-{due_at}` format shall remain supported through a controlled compatibility and migration mechanism.

### 61\. Atomic execution claiming

The authoritative execution infrastructure must support an atomic claim operation.

Conceptually:

```text
claim_occurrence(
    occurrence_reference,
    worker_identity,
    authority_context,
    expected_state
)
```

Possible outcomes:

| Outcome       | Meaning                                      |
| ------------- | -------------------------------------------- |
| Acquired      | Execution ownership established              |
| Already owned | Another valid attempt owns execution         |
| Completed     | Occurrence already completed                 |
| Recoverable   | Recovery may be acquired atomically          |
| Waiting       | Dependencies or approvals remain outstanding |
| Refused       | Execution is not authorised                  |
| Uncertain     | Authoritative state must be reconciled       |

The existing `Resumed` behaviour must not permit unrestricted takeover of an active execution.

### 62\. Leases and fencing

A lease alone is insufficient to prevent a paused or disconnected Worker from continuing after another Worker takes ownership.

The execution infrastructure must provide fencing where required.

Worker A

Original execution owner

### Epoch 41

Worker B

Authorised recovery owner

### Epoch 42

Authoritative execution boundary

Stale epoch 41: reject further protected effects

Current epoch 42: evaluate authorised continuation

Fencing must be enforced at the relevant effect boundary, not merely checked in Worker memory.

### 63\. Exactly-once effect semantics

Worker shall not claim universal exactly-once execution.

A process may crash after an effect has occurred but before receiving or recording its result.

The correct objective is:

One logical occurrence produces at most one instance of each intended authoritative effect, with recoverable execution attempts and explicit uncertain outcomes.

For supported transactional financial operations, this shall be established through authoritative idempotency, atomic persistence and verification.

For external systems that cannot provide equivalent guarantees, Worker must preserve uncertainty and require reconciliation instead of blindly repeating the effect.

### 64\. Durable step checkpoints

Consider a workload containing:

```text
Step 1: Calculate depreciation
Step 2: Commit authorised journal
Step 3: Generate supporting report
Step 4: Publish completion notification
```

If Worker crashes after Step 2, it must not automatically repeat Step 2.

Calculate depreciation

Completed

Commit authorised journal

Durably committed

Generate supporting report

Pending

Publish notification

Pending

Recovery reconciles the existing journal commitment and continues outstanding work.

The authoritative checkpoint must identify the effect, its status and the evidence required to resume safely.

### 65\. Completion and finalisation

The existing implementation performs:

```text
Execute action
    ↓
Record completion
    ↓
Create notification
    ↓
Advance schedule
```

A failure between these operations can leave inconsistent finalisation state.

The target architecture shall establish a durable completion contract.

```mermaid
flowchart TD
    A[Authoritative operation] --> B[Durable outcome]
    B --> C[Record execution completion]
    C --> D[Record outstanding obligations]
    D --> E[Schedule advancement]
    D --> F[Completion event]
    D --> G[Notification delivery]
    E --> H[Finalisation reconciled]
    F --> H
    G --> H
```

Where supported, completion and durable obligations should be recorded atomically.

Otherwise, authoritative reconciliation must make the sequence recoverable.

### 66\. Cancellation

Cancellation shall distinguish:

| State                     | Required behaviour                               |
| ------------------------- | ------------------------------------------------ |
| Pending                   | May be cancelled before execution                |
| Claimed                   | Release ownership safely                         |
| Running before commitment | Cancel where supported                           |
| Running during commitment | Resolve actual authoritative outcome             |
| Financially committed     | Cannot erase the committed effect                |
| Finalising                | Preserve outstanding completion obligations      |
| Uncertain                 | Reconcile before declaring cancellation complete |

Cancellation must never be treated as permission to delete immutable financial records.

### 67\. Retry classification

| Failure category               | Required treatment                       |
| ------------------------------ | ---------------------------------------- |
| Temporary network failure      | Retry under authoritative policy         |
| Temporary database contention  | Bounded retry                            |
| Invalid input                  | Refuse without automatic repetition      |
| Missing permission             | Refuse or wait for authorised resolution |
| Approval required              | Wait                                     |
| Dependency unavailable         | Defer                                    |
| Conflicting financial state    | Reconcile                                |
| Uncertain financial commitment | Verify original operation                |
| Permanent business failure     | Record authoritative failure             |
| Corrupted execution evidence   | Quarantine and investigate               |
| Resource exhaustion            | Defer or apply backpressure              |

Worker shall not implement one universal retry rule for all failures.

### PART VII — SCHEDULING AND TEMPORAL CORRECTNESS

### 68\. Scheduling models

The existing implementation supports one-time, interval and monthly recurrence.

The target scheduling interfaces should accommodate:

| Model               | Example                                              |
| ------------------- | ---------------------------------------------------- |
| One-time            | Execute at a specified instant                       |
| Fixed interval      | Every configured duration                            |
| Calendar recurrence | First day of each month                              |
| Business calendar   | Next applicable working day                          |
| Fiscal recurrence   | End of configured financial period                   |
| Event-driven        | Execute after an authoritative event                 |
| Dependency-driven   | Execute after prerequisite completion                |
| On-demand           | Execute an authorised submitted operation            |
| Conditional         | Execute when an authoritative condition is satisfied |

Generic recurrence calculations belong to Runtime and applicable Common calendar facilities.

### 69\. Missed-occurrence policies

The current Worker advances recurring rules past the present time, skipping missed periods.

That behaviour is not suitable for every financial workload.

The authoritative schedule must specify its missed-occurrence policy.

| Policy           | Behaviour                                               |
| ---------------- | ------------------------------------------------------- |
| Skip             | Ignore missed occurrences with recorded policy evidence |
| Latest only      | Execute the most recent eligible occurrence             |
| Catch up         | Execute all required outstanding occurrences            |
| Coalesce         | Combine occurrences where semantically permitted        |
| Reconcile        | Determine which effects already exist                   |
| Require approval | Wait for authorised resolution                          |
| Expire           | Refuse occurrences outside their valid window           |

### Illustrative example

### Missed monthly workload simulator

Missed months

### 3

Catch up every required occurrence

Latest occurrence only

Skip missed occurrences

Require approval

Occurrences selected

### 3

Awaiting approval

### 0

Occurrence 1

Selected

Occurrence 2

Selected

Occurrence 3

Selected

Illustrative policy behaviour, not a financial calculation or an implemented Worker feature.

Financial domains must determine which policy is valid.

A missed depreciation period must not be silently discarded merely because Worker was offline.

### 70\. Calendar and time correctness

The scheduling infrastructure shall distinguish:

* Scheduled instant.

* Actual execution instant.

* Financial effective date.

* Accounting period.

* Timezone.

* Business calendar.

* Fiscal calendar.

* Clock uncertainty.

* Schedule revision.

A workload executed in December may relate to November's accounting period.

Worker must not substitute its execution date for the authoritative financial effective date.

### 71\. Clock changes

The architecture shall accommodate:

* System clock adjustments.

* Clock rollback.

* Clock drift.

* Timezone changes.

* Daylight-saving transitions.

* Offline devices with uncertain clocks.

* Leap years.

* Different fiscal calendars.

Monotonic time should govern applicable elapsed-duration measurements, while authoritative civil time governs calendar occurrences.

The existing explicit `now` parameter remains valuable for deterministic verification.

### 72\. Schedule revision

A schedule may change while an occurrence is executing.

The architecture shall preserve:

```text
Rule identity
├── Current rule revision
├── Executing occurrence revision
├── Previously completed occurrences
├── Pending future occurrences
└── Authorised revision transition
```

A stale Worker must not overwrite a newer schedule using an old condition object.

Version-aware updates and authoritative schedule transition semantics are required.

### 73\. Dependency ordering

Financial workloads may require explicit prerequisites.

For example:

```mermaid
flowchart TD
    A[Period-end preparation] --> B[Depreciation]
    A --> C[Accruals]
    A --> D[Prepayments]
    A --> E[Reconciliations]
    B --> F[Authoritative adjustment verification]
    C --> F
    D --> F
    E --> F
    F --> G[Required approvals]
    G --> H[Authorised period closure]
```

Worker shall not infer dependencies merely from execution times or alphabetical rule ordering.

The authoritative workflow or application contract shall define them.

### PART VIII — FINANCIAL INTEGRITY

### 74\. Relationship with Ledger Core

Worker shall never become a financial recording engine.

```text
Worker
    ↓
Runtime execution
    ↓
Application use case / Automation Hands
    ↓
Authoritative financial domain
    ↓
Ledger Core
    ↓
Database adapter
```

Ledger Core remains authoritative for financial recording and applicable ledger invariants.

### 75\. Prohibited financial duplication

Worker shall not independently implement:

| Capability              | Authoritative owner                              |
| ----------------------- | ------------------------------------------------ |
| Double-entry validation | Ledger Core                                      |
| Journal immutability    | Ledger Core                                      |
| Journal reversals       | Ledger Core                                      |
| Ledger hash chains      | Ledger Core                                      |
| Monetary arithmetic     | Common and applicable financial components       |
| Accounting recognition  | Accounting                                       |
| Depreciation            | Assets                                           |
| Inventory valuation     | Authoritative inventory and valuation components |
| Payroll calculations    | Payroll                                          |
| Tax calculations        | Taxation                                         |
| Actuarial calculations  | Actuarial and applicable domains                 |
| Financial reporting     | Reporting and Ledger Services                    |
| Financial authorisation | Security and access control                      |

Worker shall transport authoritative inputs, invoke approved operations and record execution evidence.

### 76\. Financial operation identity

Every financial background operation must have a stable logical identity.

For example:

```text
Book: book-123
Operation: depreciation
Asset: asset-456
Financial period: 2026-11
Authoritative occurrence: occurrence-reference
```

Repeated execution attempts must resolve to the same intended effect.

The authoritative financial component must reject incompatible reuse of that identity.

### 77\. Exact monetary preservation

Worker shall consume authoritative `Money` and canonical wire representations.

It shall not:

* Convert exact Money into `f64`.

* Independently round financial results.

* Apply an assumed currency precision.

* Change historical exchange rates.

* Recalculate committed amounts during retry.

The established six-decimal wire boundary must not be confused with the full precision required by underlying financial calculations and storage.

### 78\. Accounting standards

Worker shall host workloads governed by applicable accounting standards, including IFRS, IPSAS and national requirements.

It must not contain a separate accounting standards engine.

Recognition, measurement, presentation, disclosure and period treatment shall be determined by authoritative accounting and standards components.

### 79\. Continuous financial reporting

Vimbai must support viewing financial statements at any applicable minute, hour, day, month or year without waiting for routine period closure.

Worker may host:

* Report preparation.

* Projection refresh.

* Reconciliation.

* Large report generation.

* Consolidation workloads.

* Scheduled report publication.

However, ordinary authoritative transaction commitment must not depend on a periodic Worker tick.

If a report projection is maintained asynchronously, its freshness and authoritative checkpoint must be explicit.

The user must not be shown stale projections as though they represent complete current financial state.

### 80\. Period closure

Worker shall execute period closure only through an authorised application operation.

Period closure must verify applicable prerequisites, financial consistency, security decisions and required approvals.

An unavailable Worker must not prevent users from accessing already committed financial information.

### 81\. Actuarial workloads

Actuarial background processing may be computationally intensive.

Worker shall bind applicable:

| Information    | Required preservation            |
| -------------- | -------------------------------- |
| Model          | Authoritative model reference    |
| Model revision | Exact revision used              |
| Assumptions    | Approved assumption set          |
| Valuation date | Authoritative effective date     |
| Inputs         | Traceable data references        |
| Scenario       | Reproducible scenario identity   |
| Output         | Authoritative calculation result |
| Evidence       | Verification and provenance      |

Worker must not independently implement mortality models, discount curves, pension liability calculations or insurance reserves.

### PART IX — SECURITY AND ZERO TRUST

### 82\. Execution authority

Background execution must not be more privileged than an equivalent authorised interactive operation.

The fact that a user created an automation rule does not automatically authorise that rule forever.

Every execution must establish applicable current or valid delegated authority.

1

Service identity

Which Worker instance is executing?

2

Delegated authority

Who authorised this workload?

3

Tenancy

Which organisation and Book are affected?

4

Access control

Which operation is permitted?

5

Security policy

Which obligations and restrictions apply?

6

Authoritative execution

Can the operation safely proceed?

### 83\. Security decisions

Worker shall consume authoritative security outcomes.

| Decision          | Worker behaviour                                   |
| ----------------- | -------------------------------------------------- |
| Permit            | Proceed under applicable obligations               |
| Deny              | Refuse                                             |
| Approval required | Wait for authoritative approval                    |
| Step-up required  | Request appropriate reauthorisation                |
| Indeterminate     | Fail closed for protected effects                  |
| Not applicable    | Follow the authoritative policy-composition result |

Worker must not interpret an unavailable or unknown security decision as permission.

### 84\. Delegated execution

A delegated workload shall be bound to applicable:

* Authorising principal.

* Service principal.

* Organisation.

* Book.

* Operation.

* Resource scope.

* Delegation validity.

* Authority revision.

* Security obligations.

* Revocation conditions.

Delegation must not grant broader authority than the originating principal is permitted to delegate.

### 85\. Revocation

Worker shall respect authoritative changes to:

* User membership.

* Organisation roles.

* Book access.

* Service credentials.

* Device authority.

* Delegated permissions.

* Security policy.

* Installation trust.

Revocation shall prevent new unauthorised effects.

Already committed financial effects remain subject to authoritative correction procedures, not automatic deletion.

### 86\. Threat model

| Threat                                  | Required protection                             |
| --------------------------------------- | ----------------------------------------------- |
| Two workers execute the same occurrence | Atomic ownership and effect idempotency         |
| Stale worker continues after takeover   | Fencing                                         |
| Forged workload submission              | Authoritative identity and operation validation |
| Rule owner loses authority              | Execution-time authorisation                    |
| Cross-Book workload                     | Verified scope isolation                        |
| Malicious automation action             | Registered handler and capability validation    |
| Replayed event                          | Authoritative consumer idempotency              |
| Changed payload under reused identity   | Conflict detection                              |
| Worker credential theft                 | Protected credentials and revocation            |
| Excessive workload submission           | Admission and resource governance               |
| Sensitive payload in logs               | Redaction                                       |
| Unauthorised external transfer          | Integration policy enforcement                  |
| Destructive maintenance operation       | Explicit authority and retention controls       |
| Compromised federation peer             | Scoped trust and authority validation           |

### PART X — OFFLINE, DISTRIBUTED AND FEDERATED EXECUTION

### 87\. Offline architecture

```text
offline/
├── mod.rs
├── local_hosting.rs
├── local_authority_binding.rs
├── local_workload_binding.rs
├── disconnected_execution.rs
├── deferred_operation.rs
├── connectivity_binding.rs
├── synchronisation_binding.rs
├── reconciliation_binding.rs
└── recovery_binding.rs
```

Vimbai Worker shall support background processing without requiring continuous internet access.

For example, an offline personal or business installation may perform authorised depreciation, local reporting and document processing using local authoritative services.

### 88\. Offline authority

Offline workloads shall be classified according to authoritative permissions.

| Classification        | Meaning                                             |
| --------------------- | --------------------------------------------------- |
| Locally authoritative | May complete under local authority                  |
| Delegated             | May execute within granted authority                |
| Provisional           | Produces a result pending authoritative acceptance  |
| Deferred              | Must wait for required connectivity or dependencies |
| Online required       | Cannot safely execute offline                       |
| Conflicting           | Requires reconciliation                             |

Offline execution must not create unrestricted competing financial authorities.

### 89\. Power-constrained environments

Worker shall accommodate devices and installations with limited electricity, battery capacity, CPU and memory.

Supported behaviour should include:

* Interruptible execution.

* Durable checkpoints.

* Low-overhead idle operation.

* Deferred nonessential workloads.

* Resource-aware processing.

* Recovery after sudden power loss.

* Resumable large computations.

A low-power device must not be required to run a full enterprise background processing infrastructure continuously.

### 90\. Distributed hosting

```text
distributed/
├── mod.rs
├── instance_identity.rs
├── deployment_context.rs
├── partition_binding.rs
├── workload_distribution_binding.rs
├── shared_ownership_binding.rs
├── authority_epoch_binding.rs
├── fencing_binding.rs
├── failover_binding.rs
├── rebalance_binding.rs
└── distributed_readiness.rs
```

Multiple Worker instances shall be able to process independent workloads concurrently.

Authoritative workload and execution state

Worker A

Worker B

Worker N

Book A

Book B

Book N

Illustrative distribution of independent work. Actual partitioning and ownership belong to authoritative Runtime and storage interfaces.

### 91\. Federation binding

```text
federation_binding/
├── mod.rs
├── peer_reference.rs
├── installation_identity.rs
├── trust_binding.rs
├── capability_binding.rs
├── delegated_workload_binding.rs
├── authority_binding.rs
├── exchange_binding.rs
├── reconciliation_binding.rs
└── federation_evidence.rs
```

Federated execution shall preserve the independence of each installation.

An external installation must not gain unrestricted authority to submit work against local Books.

Worker shall not implement its own federation protocol or distributed consensus algorithm.

### 92\. Failure isolation

| Failure                       | Intended containment            |
| ----------------------------- | ------------------------------- |
| Invalid rule                  | Affected rule                   |
| Failed execution              | Affected occurrence             |
| Resource-intensive workload   | Applicable workload allocation  |
| Book-level corruption         | Affected Book                   |
| Organisation-specific failure | Affected organisation           |
| External provider outage      | Dependent integration workloads |
| Notification failure          | Notification obligations        |
| Worker process failure        | Affected execution attempts     |
| Federation peer failure       | Affected relationship           |
| Shared database outage        | Dependent workloads             |

A shared infrastructure failure may affect multiple organisations. Stronger physical isolation requires corresponding deployment architecture.

### PART XI — RESOURCES, RESILIENCE AND RECOVERY

### 93\. Resource governance

```text
resources/
├── mod.rs
├── workload_classification.rs
├── resource_requirements.rs
├── resource_policy_reference.rs
├── cpu_binding.rs
├── memory_binding.rs
├── storage_binding.rs
├── network_binding.rs
├── concurrency_budget_binding.rs
├── tenant_budget_binding.rs
├── energy_policy_binding.rs
├── backpressure_binding.rs
└── resource_report.rs
```

Worker shall declare resource requirements to Runtime.

It shall not implement another resource scheduler.

### 94\. Workload scalability

The existing limits of 500 rules and 1,000 Books must not determine the maximum size of a Vimbai installation.

The target architecture shall support bounded discovery and processing of arbitrarily large supported datasets, subject to physical resources.

| Existing approach                   | Target approach                               |
| ----------------------------------- | --------------------------------------------- |
| Full Book scan                      | Indexed or paginated authorised discovery     |
| Fixed rule list                     | Due-work discovery                            |
| Entire pass accumulated in a vector | Bounded or streamed outcomes                  |
| Sequential processing               | Resource-aware parallelism                    |
| Global pass failure                 | Scoped failure isolation                      |
| Fixed polling interval              | Configurable wake and scheduling policy       |
| Fixed cleanup batch                 | Bounded continuation with progress guarantees |

No arbitrary hardcoded business-volume ceilings shall be introduced.

Operational limits remain necessary for safety and resource protection.

### 95\. Resilience

```text
resilience/
├── mod.rs
├── dependency_health.rs
├── failure_classification.rs
├── retry_policy_binding.rs
├── circuit_policy_binding.rs
├── isolation_binding.rs
├── degraded_mode.rs
├── backpressure_binding.rs
├── workload_deferral.rs
└── resilience_report.rs
```

Worker shall integrate shared resilience mechanisms.

A dependency failure affecting one workload family should not unnecessarily prevent independent workloads from executing.

### 96\. Recovery

```text
recovery/
├── mod.rs
├── startup_recovery.rs
├── interrupted_execution.rs
├── ownership_recovery.rs
├── checkpoint_recovery.rs
├── uncertain_effect.rs
├── finalisation_recovery.rs
├── dependency_recovery.rs
├── authority_recovery.rs
├── quarantine_binding.rs
└── recovery_report.rs
```

Recovery shall begin by establishing the actual authoritative state.

It must not assume that an operation failed merely because Worker crashed before recording completion.

### 97\. Failure recovery matrix

| Failure                           | Required behaviour                       |
| --------------------------------- | ---------------------------------------- |
| Crash before claim                | Work remains discoverable                |
| Crash after claim                 | Authorised ownership recovery            |
| Crash before financial commitment | Safe continuation where established      |
| Crash after commitment            | Reconcile original effect                |
| Crash before notification         | Deliver outstanding obligation           |
| Crash before schedule advancement | Repair schedule without repeating effect |
| Database outage                   | Defer affected work                      |
| Storage exhausted                 | Refuse unsafe writes                     |
| Clock rollback                    | Preserve occurrence identity             |
| Lease expires                     | Stop stale protected effects             |
| Security unavailable              | Fail closed where required               |
| External outcome uncertain        | Reconcile before retry                   |
| Invalid checkpoint                | Refuse or quarantine                     |
| Corrupted evidence                | Preserve evidence and investigate        |

### 98\. Self-healing

Worker may integrate authoritative self-healing mechanisms for execution recovery, dependency reconnection and controlled workload reassignment.

Self-healing must never mean silently modifying financial records, overriding security policy or treating unknown outcomes as successful.

### 99\. Maintenance

```text
maintenance/
├── mod.rs
├── maintenance_context.rs
├── admission_control.rs
├── draining.rs
├── retention_binding.rs
├── idempotency_cleanup_binding.rs
├── migration_barrier.rs
├── upgrade_coordination.rs
├── maintenance_verification.rs
└── maintenance_completion.rs
```

The existing `prune_claims()` function shall become a hosted authoritative maintenance operation.

### 100\. Idempotency retention

The existing implementation uses:

```rust
pub const CLAIM_LIFETIME_SECONDS: f64 = 86_400.0;
```

This is a fixed 24-hour retention period for completed request claims.

The expanded architecture shall distinguish:

| Record category            | Retention authority                      |
| -------------------------- | ---------------------------------------- |
| Short-lived request claims | Authoritative request idempotency policy |
| Financial effect identity  | Financial integrity requirements         |
| Execution attempts         | Execution retention policy               |
| Security evidence          | Security and compliance policy           |
| Audit evidence             | Audit and retention requirements         |
| Legal hold records         | Applicable legal authority               |

Deleting a request claim must not make an already committed financial operation executable again.

### 101\. Graceful shutdown

```mermaid
flowchart TD
    A[Shutdown requested] --> B[Stop new workload admission]
    B --> C[Identify active executions]
    C --> D[Complete or checkpoint safely]
    D --> E[Reconcile uncertain effects]
    E --> F[Release applicable ownership]
    F --> G[Close dependencies]
    G --> H[Publish termination outcome]
```

If shutdown cannot complete within the configured policy, remaining work must stay recoverable.

### PART XII — APPLICATION COORDINATION

### 102\. Coordination directory

```text
coordination/
├── mod.rs
├── api_server.rs
├── local_runtime.rs
├── sync_server.rs
├── store_move.rs
├── maintenance_barrier.rs
├── deployment_transition.rs
├── authority_transition.rs
└── compatibility_transition.rs
```

### 103\. API Server integration

API Server may submit authorised asynchronous workloads.

Worker shall consume them through published application and Runtime contracts.

API Server and Worker must share the same business operation semantics.

### 104\. Local Runtime integration

Local Runtime may host background execution through the shared Runtime or a supported Worker host interface.

A separate always-running Worker process should not be mandatory on mobile devices where embedded hosting is more appropriate.

### 105\. Sync Server integration

Sync Server shall remain responsible for network synchronisation hosting.

Worker may host background reconciliation, replication preparation and recovery operations delegated by Offline Sync.

It must not implement another push/pull protocol.

### 106\. Store Move integration

Worker shall participate in controlled storage migration.

```mermaid
flowchart TD
    A[Store Move requests barrier] --> B[Worker restricts affected admission]
    B --> C[Active work completes or checkpoints]
    C --> D[Authoritative execution state reconciled]
    D --> E[Store Move verifies destination]
    E --> F[Authorised storage transition]
    F --> G[Worker binds verified storage]
    G --> H[Resume eligible work]
```

A stale Worker must not continue writing to a retired storage authority.

### PART XIII — HEALTH, ADMINISTRATION AND OBSERVABILITY

### 107\. Health

```text
health/
├── mod.rs
├── liveness.rs
├── startup.rs
├── readiness.rs
├── dependency_status.rs
├── execution_status.rs
├── degraded_status.rs
├── maintenance_status.rs
└── health_report.rs
```

Worker health must distinguish a running process from a process that is actually able to execute eligible workloads.

An idle Worker may be healthy.

A Worker continuously failing every execution pass must not appear fully operational merely because its process remains alive.

### 108\. Administration

```text
administration/
├── mod.rs
├── administrative_context.rs
├── authorisation_binding.rs
├── worker_status.rs
├── capability_status.rs
├── workload_status.rs
├── pause_binding.rs
├── resume_binding.rs
├── cancellation_binding.rs
├── recovery_binding.rs
├── maintenance_binding.rs
└── diagnostic_binding.rs
```

Administrative controls shall require appropriate authorisation.

Worker does not need to expose a public administrative HTTP server by default.

### 109\. Observability

```text
observability/
├── mod.rs
├── correlation.rs
├── logging_binding.rs
├── tracing_binding.rs
├── metrics_binding.rs
│
├── execution/
│   ├── mod.rs
│   ├── execution_metrics.rs
│   ├── completion_metrics.rs
│   ├── failure_metrics.rs
│   └── duration_metrics.rs
│
├── operations/
│   ├── mod.rs
│   ├── backlog_metrics.rs
│   ├── scheduling_metrics.rs
│   ├── recovery_metrics.rs
│   └── dependency_metrics.rs
│
└── resources/
    ├── mod.rs
    ├── cpu_metrics.rs
    ├── memory_metrics.rs
    └── resource_pressure_metrics.rs
```

Observability shall support operational measurements without disclosing confidential financial information.

### 110\. Operational measurements

| Measurement               | Purpose                                     |
| ------------------------- | ------------------------------------------- |
| Eligible workload backlog | Understand pending work                     |
| Scheduling delay          | Measure delay from due time                 |
| Execution duration        | Measure processing performance              |
| Successful outcomes       | Verify completed work                       |
| Failed outcomes           | Investigate execution failures              |
| Deferred workloads        | Identify unavailable dependencies           |
| Ownership contention      | Understand concurrent execution pressure    |
| Recovery attempts         | Assess interrupted execution                |
| Uncertain outcomes        | Identify reconciliation requirements        |
| Resource consumption      | Assess capacity                             |
| Finalisation backlog      | Identify outstanding completion obligations |

These are operational infrastructure measurements, not hardcoded business thresholds or unsolicited financial recommendations.

### 111\. Compatibility

```text
compatibility/
├── mod.rs
├── legacy_tick.rs
├── legacy_tick_book.rs
├── legacy_claim.rs
├── legacy_run_identity.rs
├── legacy_schedule.rs
├── legacy_environment.rs
├── legacy_storage.rs
├── legacy_execution_status.rs
└── deprecation.rs
```

Existing public functions shall be preserved or migrated through documented compatibility procedures.

### 112\. Diagnostics

```text
diagnostics/
├── mod.rs
├── startup_report.rs
├── configuration_report.rs
├── dependency_report.rs
├── workload_report.rs
├── execution_report.rs
├── recovery_report.rs
├── compatibility_report.rs
├── support_bundle.rs
└── redaction.rs
```

Diagnostic reports must not expose credentials, encryption keys or unauthorised financial data.

### 113\. Errors

```text
errors/
├── mod.rs
├── worker_error.rs
├── configuration_error.rs
├── startup_error.rs
├── admission_error.rs
├── authority_error.rs
├── ownership_error.rs
├── execution_error.rs
├── dependency_error.rs
├── recovery_error.rs
├── finalisation_error.rs
├── shutdown_error.rs
└── mapping.rs
```

Errors shall preserve authoritative failure classifications rather than flatten every failure into a generic string.

### PART XIV — CONFIGURATION AND DEPLOYMENT

### 114\. Proposed configuration

```toml
version = 1

[worker]
instance_ref = "worker-instance"
mode = "continuous"

[runtime]
policy_ref = "worker-runtime-policy"

[storage]
backend_ref = "authoritative-storage"
durability_policy_ref = "execution-durability"

[identity]
service_identity_ref = "worker-service"
credential_ref = "worker-credential"

[security]
policy_ref = "worker-execution-security"

[workloads]
manifest_ref = "enabled-worker-workloads"

[scheduling]
policy_ref = "worker-scheduling"

[resources]
policy_ref = "worker-resource-governance"

[recovery]
policy_ref = "worker-recovery"

[observability]
policy_ref = "local-operational-evidence"

[shutdown]
policy_ref = "worker-shutdown"
```

This is a proposed configuration model, not an existing supported configuration file.

### 115\. Configuration directory

```text
configuration/
├── README.md
├── defaults.toml
├── worker.example.toml
│
├── execution/
│   ├── single-pass.toml
│   ├── continuous.toml
│   └── embedded.example.toml
│
├── storage/
│   ├── local.example.toml
│   └── deployment.example.toml
│
├── resources/
│   ├── constrained.example.toml
│   └── distributed.example.toml
│
├── security/
│   ├── service-identity.example.toml
│   └── delegation.example.toml
│
└── environments/
    ├── development.toml
    ├── testing.toml
    └── production.example.toml
```

### 116\. Storage deployment

| Backend    | Intended role                          |
| ---------- | -------------------------------------- |
| SQLite     | Supported local and embedded execution |
| PostgreSQL | Deployment persistence                 |
| JSON file  | Existing compatibility path            |
| Neo4j      | Legacy migration where supported       |
| In-memory  | Verification and testing               |

Worker shall respect the authoritative database backend policy.

The current file-backed implementation must not be assumed safe for concurrent independent processes without verified cross-process persistence guarantees.

### 117\. Deployment directory

```text
deployment/
├── README.md
│
├── local/
│   ├── deployment.md
│   └── configuration.example.toml
│
├── standalone/
│   ├── deployment.md
│   └── configuration.example.toml
│
├── supervised/
│   ├── deployment.md
│   └── supervisor-integration.md
│
├── container/
│   ├── deployment.md
│   └── health-probes.md
│
├── self-hosted/
│   ├── deployment.md
│   └── security-configuration.md
│
├── distributed/
│   ├── deployment.md
│   ├── workload-distribution.md
│   ├── failover.md
│   └── rolling-upgrades.md
│
└── federation/
    ├── deployment.md
    └── trust-configuration.md
```

Existing repository-level deployment infrastructure shall be reused rather than duplicated.

### 118\. Independent scaling

Worker shall be independently scalable from API Server and Sync Server.

### Illustrative Worker capacity model

Worker instances

4

Operations per second per instance

25

Pending operations

10,000

Ideal aggregate throughput

### 100

operations/second

Ideal backlog processing time

### 1.67

minutes

Idealised linear scaling only. Actual throughput depends on storage contention, workload dependencies, CPU, network, security and financial consistency requirements. These are not measured Vimbai benchmarks.

Increasing Worker instances must not weaken financial correctness.

### PART XV — DOCUMENTATION ARCHITECTURE

### 119\. Master documents

```text
AGENTS.md
README.md
CHANGELOG.md
WORKER-DESIGN.md
WORKER-CONTRACT.md
```

| Document           | Responsibility                           |
| ------------------ | ---------------------------------------- |
| AGENTS.md          | Worker-specific engineering requirements |
| README.md          | Supported operation and deployment       |
| CHANGELOG.md       | Version and compatibility history        |
| WORKER-DESIGN.md   | Comprehensive architecture               |
| WORKER-CONTRACT.md | Normative guarantees                     |

### 120\. Normative contracts

```text
contracts/
├── HOSTING-CONTRACT.md
├── CONFIGURATION-CONTRACT.md
├── BOOTSTRAP-CONTRACT.md
├── LIFECYCLE-CONTRACT.md
├── WORKLOAD-REGISTRATION-CONTRACT.md
├── DISCOVERY-CONTRACT.md
├── ADMISSION-CONTRACT.md
├── SCHEDULING-BINDING-CONTRACT.md
├── EXECUTION-HOSTING-CONTRACT.md
├── OWNERSHIP-BINDING-CONTRACT.md
├── OCCURRENCE-BINDING-CONTRACT.md
├── CHECKPOINT-BINDING-CONTRACT.md
├── FINALISATION-CONTRACT.md
├── AUTOMATION-BINDING-CONTRACT.md
├── WORKFLOW-BINDING-CONTRACT.md
├── APPLICATION-BINDING-CONTRACT.md
├── RUNTIME-BINDING-CONTRACT.md
├── STORAGE-BINDING-CONTRACT.md
├── EVENTS-BINDING-CONTRACT.md
├── IDENTITY-BINDING-CONTRACT.md
├── SECURITY-BINDING-CONTRACT.md
├── ACCESS-CONTROL-BINDING-CONTRACT.md
├── TENANCY-BINDING-CONTRACT.md
├── BOOK-BINDING-CONTRACT.md
├── IDEMPOTENCY-BINDING-CONTRACT.md
├── CONCURRENCY-BINDING-CONTRACT.md
├── TRANSACTION-BINDING-CONTRACT.md
├── NOTIFICATION-BINDING-CONTRACT.md
├── OFFLINE-HOSTING-CONTRACT.md
├── DISTRIBUTED-HOSTING-CONTRACT.md
├── FEDERATION-BINDING-CONTRACT.md
├── RESOURCE-CONTRACT.md
├── RESILIENCE-CONTRACT.md
├── RECOVERY-CONTRACT.md
├── MAINTENANCE-CONTRACT.md
├── HEALTH-CONTRACT.md
├── ADMINISTRATION-CONTRACT.md
├── OBSERVABILITY-CONTRACT.md
└── COMPATIBILITY-CONTRACT.md
```

These documents shall specify Worker obligations rather than reproduce the complete contracts of other components.

### 121\. Machine-readable specifications

```text
specifications/
├── configuration/
│   └── worker.schema.json
│
├── hosting/
│   ├── worker-capabilities.schema.json
│   └── hosting-mode.schema.json
│
├── registry/
│   └── workload-host-descriptor.schema.json
│
├── lifecycle/
│   └── worker-state.schema.json
│
├── operations/
│   ├── worker-status.schema.json
│   ├── pass-report.schema.json
│   └── termination-report.schema.json
│
├── administration/
│   ├── maintenance-request.schema.json
│   └── administrative-result.schema.json
│
└── diagnostics/
    ├── startup-report.schema.json
    └── diagnostic-report.schema.json
```

Canonical execution, occurrence, financial, workflow and event schemas shall be referenced from their authoritative owners.

### 122\. Comprehensive supporting documentation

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
│   ├── HOSTING_ARCHITECTURE.md
│   ├── APPLICATION_COMPOSITION.md
│   ├── WORKLOAD_REGISTRATION.md
│   ├── EXECUTION_LIFECYCLE.md
│   ├── PROCESS_LIFECYCLE.md
│   ├── TRUST_BOUNDARIES.md
│   ├── FAILURE_ISOLATION.md
│   └── DISTRIBUTED_HOSTING.md
│
├── execution/
│   ├── OCCURRENCE_IDENTITY.md
│   ├── ATTEMPT_IDENTITY.md
│   ├── EFFECT_IDENTITY.md
│   ├── ATOMIC_CLAIMING.md
│   ├── LEASES_AND_FENCING.md
│   ├── DURABLE_CHECKPOINTS.md
│   ├── EXECUTION_FINALISATION.md
│   ├── UNCERTAIN_OUTCOMES.md
│   ├── CANCELLATION.md
│   ├── RETRY_CLASSIFICATION.md
│   └── EXECUTION_RECOVERY.md
│
├── scheduling/
│   ├── SCHEDULE_BINDING.md
│   ├── RECURRENCE.md
│   ├── CALENDAR_BINDING.md
│   ├── CLOCK_CORRECTNESS.md
│   ├── MISSED_OCCURRENCES.md
│   ├── SCHEDULE_REVISIONS.md
│   └── DEPENDENCY_ORDERING.md
│
├── financial/
│   ├── LEDGER_CORE_BOUNDARY.md
│   ├── ACCOUNTING_BOUNDARY.md
│   ├── FINANCIAL_EFFECT_IDEMPOTENCY.md
│   ├── EXACT_MONETARY_PRESERVATION.md
│   ├── PERIOD_END_EXECUTION.md
│   ├── CONTINUOUS_REPORTING.md
│   ├── ACTUARIAL_WORKLOADS.md
│   └── FINANCIAL_RECOVERY.md
│
├── integration/
│   ├── COMMON_INTEGRATION.md
│   ├── RUNTIME_INTEGRATION.md
│   ├── APPLICATION_INTEGRATION.md
│   ├── AUTOMATION_INTEGRATION.md
│   ├── AUTOMATION_HANDS_INTEGRATION.md
│   ├── WORKFLOW_INTEGRATION.md
│   ├── DATABASE_INTEGRATION.md
│   ├── EVENTS_INTEGRATION.md
│   ├── NOTIFICATIONS_INTEGRATION.md
│   ├── SECURITY_INTEGRATION.md
│   ├── IDENTITY_INTEGRATION.md
│   ├── RBAC_INTEGRATION.md
│   ├── ABAC_INTEGRATION.md
│   ├── TENANCY_INTEGRATION.md
│   ├── BOOKS_INTEGRATION.md
│   ├── DOCUMENTS_INTEGRATION.md
│   ├── MULTIMODAL_INTEGRATION.md
│   ├── INTELLIGENCE_INTEGRATION.md
│   ├── OFFLINE_SYNC_INTEGRATION.md
│   ├── CACHE_INTEGRATION.md
│   ├── PROVIDER_INTEGRATION.md
│   ├── API_SERVER_INTEGRATION.md
│   ├── LOCAL_RUNTIME_INTEGRATION.md
│   ├── SYNC_SERVER_INTEGRATION.md
│   └── STORE_MOVE_INTEGRATION.md
│
├── security/
│   ├── THREAT_MODEL.md
│   ├── SERVICE_IDENTITY.md
│   ├── DELEGATED_AUTHORITY.md
│   ├── EXECUTION_AUTHORISATION.md
│   ├── ZERO_TRUST.md
│   ├── REVOCATION.md
│   ├── TENANT_ISOLATION.md
│   ├── CREDENTIAL_PROTECTION.md
│   ├── REPLAY_PROTECTION.md
│   └── DIAGNOSTIC_REDACTION.md
│
├── operations/
│   ├── INSTALLATION.md
│   ├── CONFIGURATION.md
│   ├── SINGLE_PASS_OPERATION.md
│   ├── CONTINUOUS_OPERATION.md
│   ├── EMBEDDED_OPERATION.md
│   ├── OFFLINE_OPERATION.md
│   ├── SELF_HOSTING.md
│   ├── DISTRIBUTED_DEPLOYMENT.md
│   ├── FEDERATED_DEPLOYMENT.md
│   ├── RESOURCE_GOVERNANCE.md
│   ├── POWER_CONSTRAINED_OPERATION.md
│   ├── HEALTH_MONITORING.md
│   ├── GRACEFUL_SHUTDOWN.md
│   ├── MAINTENANCE.md
│   └── TROUBLESHOOTING.md
│
├── compatibility/
│   ├── EXISTING_PUBLIC_FUNCTIONS.md
│   ├── EXISTING_ENVIRONMENT.md
│   ├── EXISTING_EXECUTION_IDENTITIES.md
│   ├── EXISTING_SCHEDULES.md
│   ├── EXISTING_STORAGE.md
│   └── UPGRADE_POLICY.md
│
├── verification/
│   ├── TEST_STRATEGY.md
│   ├── PROCESS_LEVEL_VERIFICATION.md
│   ├── CONCURRENT_WORKER_VERIFICATION.md
│   ├── CRASH_RECOVERY_VERIFICATION.md
│   ├── FINANCIAL_EFFECT_VERIFICATION.md
│   ├── SECURITY_VERIFICATION.md
│   ├── SCHEDULING_VERIFICATION.md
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
    ├── registry/
    ├── discovery/
    ├── admission/
    ├── scheduling_binding/
    ├── execution/
    ├── ownership_binding/
    ├── occurrence_binding/
    ├── checkpoint_binding/
    ├── finalisation/
    ├── automation_binding/
    ├── workflow_binding/
    ├── application_binding/
    ├── workloads/
    ├── events_binding/
    ├── runtime_binding/
    ├── storage_binding/
    ├── identity_binding/
    ├── security_binding/
    ├── access_control_binding/
    ├── tenancy_binding/
    ├── book_binding/
    ├── idempotency_binding/
    ├── concurrency_binding/
    ├── transaction_binding/
    ├── notification_binding/
    ├── integration_binding/
    ├── offline/
    ├── distributed/
    ├── federation_binding/
    ├── coordination/
    ├── resources/
    ├── resilience/
    ├── recovery/
    ├── maintenance/
    ├── health/
    ├── administration/
    ├── observability/
    ├── compatibility/
    ├── diagnostics/
    └── errors/
```

The component documentation hierarchy shall mirror every substantive source file and nested directory.

### 123\. Operational runbooks

```text
runbooks/
├── FIRST_START.md
├── SERVICE_IDENTITY_PROVISIONING.md
├── SINGLE_PASS_EXECUTION.md
├── CONTINUOUS_EXECUTION.md
├── WORKLOAD_BACKLOG.md
├── FAILED_EXECUTION.md
├── INTERRUPTED_EXECUTION.md
├── UNCERTAIN_FINANCIAL_EFFECT.md
├── OWNERSHIP_LOSS.md
├── STALE_WORKER.md
├── MISSED_SCHEDULE.md
├── FAILED_FINALISATION.md
├── NOTIFICATION_FAILURE.md
├── DATABASE_UNAVAILABLE.md
├── SECURITY_UNAVAILABLE.md
├── RESOURCE_EXHAUSTION.md
├── POWER_FAILURE.md
├── NETWORK_PARTITION.md
├── GRACEFUL_SHUTDOWN.md
├── ROLLING_UPGRADE.md
├── STORE_MOVE_CUTOVER.md
└── SECURITY_INCIDENT.md
```

### 124\. Per-file design standard

Every substantive source file shall have a corresponding design specification covering:

| Section           | Required information                          |
| ----------------- | --------------------------------------------- |
| Purpose           | Reason for existence                          |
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
| State             | Lifecycle and ownership                       |
| Algorithms        | Host-specific processing                      |
| Persistence       | Authoritative storage interactions            |
| Atomicity         | Applicable transaction boundaries             |
| Concurrency       | Execution and ordering guarantees             |
| Idempotency       | Repeated-operation semantics                  |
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
| Traceability      | Related requirements                          |

### PART XVI — TESTING AND VERIFICATION

### 125\. Expanded test architecture

```text
tests/
├── deployment_store.rs
├── offline.rs
│
├── support/
│   ├── mod.rs
│   ├── process_host.rs
│   ├── test_clock.rs
│   ├── test_identity.rs
│   ├── test_book.rs
│   ├── test_workload.rs
│   ├── temporary_storage.rs
│   └── failure_injection.rs
│
├── configuration/
│   ├── existing_environment.rs
│   ├── invalid_configuration.rs
│   ├── backend_selection.rs
│   └── single_pass_exit_status.rs
│
├── lifecycle/
│   ├── startup.rs
│   ├── readiness.rs
│   ├── idle_operation.rs
│   ├── graceful_shutdown.rs
│   └── restart.rs
│
├── discovery/
│   ├── paginated_books.rs
│   ├── paginated_rules.rs
│   ├── due_work.rs
│   ├── continuation.rs
│   └── fairness.rs
│
├── scheduling/
│   ├── one_time.rs
│   ├── interval.rs
│   ├── calendar_recurrence.rs
│   ├── missed_occurrences.rs
│   ├── clock_rollback.rs
│   ├── schedule_revision.rs
│   └── dependency_ordering.rs
│
├── ownership/
│   ├── simultaneous_claims.rs
│   ├── exclusive_recovery.rs
│   ├── lease_expiration.rs
│   ├── stale_owner.rs
│   └── fencing.rs
│
├── execution/
│   ├── successful_execution.rs
│   ├── failed_execution.rs
│   ├── durable_checkpoint.rs
│   ├── partial_completion.rs
│   ├── cancellation.rs
│   └── uncertain_outcome.rs
│
├── finalisation/
│   ├── completed_effect.rs
│   ├── notification_failure.rs
│   ├── schedule_update_failure.rs
│   ├── event_delivery_failure.rs
│   └── finalisation_recovery.rs
│
├── financial/
│   ├── no_duplicate_posting.rs
│   ├── depreciation_recovery.rs
│   ├── period_end_dependencies.rs
│   ├── exact_money_preservation.rs
│   ├── immutable_history.rs
│   └── uncertain_commit.rs
│
├── security/
│   ├── service_identity.rs
│   ├── revoked_delegation.rs
│   ├── changed_membership.rs
│   ├── cross_book_execution.rs
│   ├── cross_tenant_execution.rs
│   ├── approval_required.rs
│   └── diagnostic_redaction.rs
│
├── concurrency/
│   ├── independent_workloads.rs
│   ├── same_occurrence.rs
│   ├── concurrent_rule_revision.rs
│   ├── independent_books.rs
│   └── shared_resource_contention.rs
│
├── recovery/
│   ├── crash_before_claim.rs
│   ├── crash_after_claim.rs
│   ├── crash_after_effect.rs
│   ├── crash_during_finalisation.rs
│   ├── power_failure.rs
│   └── storage_exhaustion.rs
│
├── distributed/
│   ├── multiple_instances.rs
│   ├── worker_failover.rs
│   ├── stale_worker.rs
│   ├── authority_transition.rs
│   └── network_partition.rs
│
├── resources/
│   ├── bounded_memory.rs
│   ├── backpressure.rs
│   ├── workload_fairness.rs
│   └── constrained_device.rs
│
├── maintenance/
│   ├── claim_retention.rs
│   ├── financial_identity_preservation.rs
│   ├── maintenance_barrier.rs
│   └── storage_cutover.rs
│
└── architecture/
    ├── dependency_boundaries.rs
    ├── no_duplicate_ledger.rs
    ├── no_duplicate_runtime.rs
    ├── no_duplicate_automation.rs
    ├── no_duplicate_database.rs
    └── no_duplicate_security.rs
```

Nested test files must be connected to actual Cargo test targets.

### 126\. Critical crash-injection verification

Mandatory tests shall interrupt execution at every important boundary.

| Injection point               | Expected result                     |
| ----------------------------- | ----------------------------------- |
| Before claim                  | Work remains pending                |
| After claim                   | Safe ownership recovery             |
| Before first effect           | No duplicate effect                 |
| During transaction            | Authoritative transaction outcome   |
| After financial commitment    | Original effect recognised          |
| Before checkpoint persistence | Reconcile committed effect          |
| Before completion recording   | Recover execution outcome           |
| After completion recording    | Repair outstanding obligations      |
| Before notification           | Notification remains recoverable    |
| Before schedule advancement   | Schedule repaired without reposting |
| During ownership takeover     | Stale worker fenced                 |

### 127\. Existing test improvements

The existing tests shall be preserved and strengthened.

Required improvements include genuine simultaneous Worker processes, actual committed financial effects rather than only execution-record counts, deterministic crash injection, environment isolation, mandatory PostgreSQL verification in the release pipeline and explicit differentiation between skipped and passed tests.

### 128\. Benchmarks

```text
benches/
├── worker_startup.rs
├── idle_overhead.rs
├── workload_discovery.rs
├── workload_dispatch.rs
├── execution_hosting.rs
├── concurrent_workers.rs
├── concurrent_books.rs
├── ownership_contention.rs
├── checkpoint_overhead.rs
├── recovery_overhead.rs
├── finalisation_overhead.rs
├── memory_footprint.rs
├── constrained_device.rs
└── graceful_shutdown.rs
```

Worker benchmarks shall measure hosting and execution coordination overhead.

Financial algorithms shall be benchmarked by their authoritative components.

### 129\. Fixtures

```text
fixtures/
├── configurations/
├── synthetic_users/
├── synthetic_books/
├── synthetic_rules/
├── synthetic_workloads/
├── scheduled_occurrences/
├── interrupted_executions/
├── execution_checkpoints/
├── financial_effect_references/
├── security_cases/
├── concurrency_cases/
├── recovery_cases/
└── expected_outcomes/
```

Fixtures must not contain actual production credentials or confidential financial records.

### 130\. Acceptance scenarios

| Scenario                               | Required result                             |
| -------------------------------------- | ------------------------------------------- |
| Worker starts without required storage | Safe refusal                                |
| Invalid configuration                  | Explicit error                              |
| Single-pass execution fails            | Appropriate failure exit status             |
| No due workloads                       | Healthy idle operation                      |
| Disabled rule becomes due              | No unauthorised execution                   |
| Two workers claim same occurrence      | One valid execution owner                   |
| Worker crashes after claim             | Safe recovery                               |
| Worker crashes after posting           | No duplicate financial effect               |
| Worker loses lease                     | Stale protected effects refused             |
| Notification fails                     | Financial completion preserved              |
| Schedule advancement fails             | Recoverable finalisation                    |
| Rule changes during execution          | New revision preserved                      |
| Membership revoked                     | Unauthorised effects refused                |
| Approval required                      | Execution waits                             |
| Book A fails                           | Independent Book B continues where possible |
| More than 1,000 Books                  | All eligible work remains discoverable      |
| More than 500 rules                    | No silent omission                          |
| Worker offline for several months      | Authoritative missed-occurrence policy      |
| System clock rolls backward            | No duplicate occurrence                     |
| Power fails                            | Durable state recoverable                   |
| External result uncertain              | Reconciliation before repetition            |
| Large document workload                | Bounded resource consumption                |
| Runtime overloaded                     | Backpressure                                |
| Storage migration starts               | Controlled admission barrier                |
| Worker restarted on another instance   | Authoritative continuation                  |
| Financial report generated             | Correct checkpoint and freshness            |
| Idempotency cleanup runs               | Financial effect identity preserved         |
| New workload registered                | No unrelated Worker rewrite                 |
| PostgreSQL verification unavailable    | Release gate records missing evidence       |
| Unsupported authority transition       | Safe refusal                                |

### PART XVII — NORMATIVE INVARIANTS

### 131\. Worker invariants

| ID     | Binding requirement                                                       |
| ------ | ------------------------------------------------------------------------- |
| WK-001 | Authored Rust shall forbid unsafe code                                    |
| WK-002 | Existing package identity shall be preserved                              |
| WK-003 | Existing executable identity shall be preserved                           |
| WK-004 | No duplicate Ledger Core                                                  |
| WK-005 | No duplicate accounting engine                                            |
| WK-006 | No duplicate Automation engine                                            |
| WK-007 | No duplicate Workflow engine                                              |
| WK-008 | No duplicate Runtime                                                      |
| WK-009 | No duplicate database engine                                              |
| WK-010 | No duplicate event broker                                                 |
| WK-011 | No duplicate security policy engine                                       |
| WK-012 | No duplicate identity engine                                              |
| WK-013 | No duplicate RBAC or ABAC                                                 |
| WK-014 | No duplicate document repository                                          |
| WK-015 | No duplicate financial calculation engine                                 |
| WK-016 | Every workload shall have an authoritative owner                          |
| WK-017 | Every protected workload shall have verified execution authority          |
| WK-018 | Worker identity shall not imply unrestricted business authority           |
| WK-019 | Historical Book creator shall not establish current authority             |
| WK-020 | Occurrence identity shall remain stable across retries                    |
| WK-021 | Attempt identity shall remain distinct from occurrence identity           |
| WK-022 | Financial effect identity shall remain stable                             |
| WK-023 | Execution ownership shall be acquired atomically                          |
| WK-024 | Recovery ownership shall not be assumed from unfinished status            |
| WK-025 | Stale owners shall be fenced where required                               |
| WK-026 | Duplicate execution records shall not imply duplicate financial effects   |
| WK-027 | Conflicting identity reuse shall not be silently accepted                 |
| WK-028 | Durable checkpoints shall preserve applicable effect references           |
| WK-029 | Uncertain outcomes shall be reconciled                                    |
| WK-030 | Committed financial effects shall not be blindly repeated                 |
| WK-031 | Cancellation shall not erase committed financial history                  |
| WK-032 | Notification failure shall not invalidate financial commitment            |
| WK-033 | Schedule advancement failure shall remain recoverable                     |
| WK-034 | Completion obligations shall remain traceable                             |
| WK-035 | Monetary values shall retain authoritative precision                      |
| WK-036 | Worker shall not independently round Money                                |
| WK-037 | Financial effective dates shall remain authoritative                      |
| WK-038 | Calendar recurrence shall not assume fixed-length months                  |
| WK-039 | Missed occurrences shall follow authoritative policy                      |
| WK-040 | Required financial occurrences shall not be silently discarded            |
| WK-041 | Schedule revisions shall preserve concurrent authorised changes           |
| WK-042 | Financial prerequisites shall be explicitly established                   |
| WK-043 | Period closure shall require authoritative validation                     |
| WK-044 | Approval-required work shall remain waiting                               |
| WK-045 | Revoked authority shall not permit new protected effects                  |
| WK-046 | Unknown security decisions shall not grant permission                     |
| WK-047 | Workload discovery shall not silently omit eligible work                  |
| WK-048 | No arbitrary hardcoded business-volume ceilings                           |
| WK-049 | Physical resource limits shall be respected                               |
| WK-050 | Resource-intensive work shall support applicable backpressure             |
| WK-051 | Independent workloads shall be isolated where possible                    |
| WK-052 | Shared dependency failures shall be reported accurately                   |
| WK-053 | Offline work shall respect local and delegated authority                  |
| WK-054 | Distributed work shall respect authoritative ownership                    |
| WK-055 | Federation shall preserve installation sovereignty                        |
| WK-056 | Worker shall not implement independent consensus                          |
| WK-057 | Maintenance shall respect retention requirements                          |
| WK-058 | Cleanup shall not weaken financial idempotency                            |
| WK-059 | Logs shall protect sensitive information                                  |
| WK-060 | Health shall distinguish liveness and readiness                           |
| WK-061 | Single-pass failures shall produce accurate exit outcomes                 |
| WK-062 | Shutdown shall preserve recoverable execution state                       |
| WK-063 | Storage transitions shall respect authoritative barriers                  |
| WK-064 | Existing supported interfaces shall have compatibility paths              |
| WK-065 | Mandatory verification shall not silently skip                            |
| WK-066 | Proposed capabilities shall not be represented as implemented             |
| WK-067 | New workloads shall use published registration contracts                  |
| WK-068 | Ordinary transaction commitment shall not depend on periodic Worker ticks |
| WK-069 | Background execution shall preserve authoritative financial rules         |
| WK-070 | Financial correctness and security shall take precedence over throughput  |

### PART XVIII — IMPLEMENTATION AND MIGRATION

### 132\. Existing file mapping

| Existing component        | Proposed destination                              |
| ------------------------- | ------------------------------------------------- |
| Cargo.toml                | Preserve package and reconcile dependencies       |
| main()                    | main.rs and bootstrap/                            |
| GraphHandle               | storage_binding/                                  |
| store_from_env()          | storage_binding/backend_selection.rs              |
| interval()                | configuration/execution/polling_policy.rs         |
| once()                    | configuration/execution/hosting_mode.rs           |
| pass()                    | hosting/single_pass/                              |
| Continuous sleep loop     | Transitional hosting/continuous/                  |
| Claim                     | Compatibility and authoritative ownership binding |
| run_id()                  | occurrence_binding/legacy_identity_binding.rs     |
| due_key()                 | Canonical time migration                          |
| due_at_of()               | Schedule compatibility binding                    |
| every_of()                | Recurrence binding                                |
| repeat_of()               | Recurrence binding                                |
| is_scheduled()            | Automation eligibility binding                    |
| claim()                   | Authoritative ownership binding                   |
| run_one()                 | Execution hosting and application binding         |
| advance()                 | Authoritative schedule advancement                |
| tick_book()               | Scoped discovery and execution hosting            |
| prune_claims()            | Maintenance workload binding                      |
| tick()                    | Compatibility pass orchestration                  |
| Existing library tests    | Preserve and expand                               |
| tests/offline.rs          | Preserve process-level offline tests              |
| tests/deployment_store.rs | Preserve PostgreSQL deployment tests              |

### 133\. Implementation sequence

| Phase | Required work                                               |
| ----- | ----------------------------------------------------------- |
| 1     | Complete repository-wide discovery and ADR reconciliation   |
| 2     | Inspect Automation execution and task interfaces completely |
| 3     | Inspect Automation Hands action guarantees                  |
| 4     | Reconcile database ownership and transaction capabilities   |
| 5     | Execute existing Worker tests                               |
| 6     | Establish authoritative occurrence identity                 |
| 7     | Correct unsafe unfinished-run resumption                    |
| 8     | Establish atomic execution ownership                        |
| 9     | Integrate fencing and recovery ownership                    |
| 10    | Establish authoritative financial effect idempotency        |
| 11    | Introduce durable checkpoint integration                    |
| 12    | Correct failed-run classification                           |
| 13    | Establish recoverable finalisation                          |
| 14    | Correct notification failure behaviour                      |
| 15    | Correct schedule advancement recovery                       |
| 16    | Introduce exact temporal representations                    |
| 17    | Reconcile existing execution identifiers                    |
| 18    | Validate recurrence before effects                          |
| 19    | Establish missed-occurrence policies                        |
| 20    | Introduce schedule revision protection                      |
| 21    | Correct Book authority resolution                           |
| 22    | Integrate service identity and delegation                   |
| 23    | Integrate authoritative security decisions                  |
| 24    | Replace fixed discovery limits                              |
| 25    | Establish bounded processing                                |
| 26    | Isolate Book and workload failures                          |
| 27    | Correct idempotency retention ownership                     |
| 28    | Introduce typed configuration                               |
| 29    | Correct single-pass exit semantics                          |
| 30    | Introduce structured lifecycle management                   |
| 31    | Introduce graceful shutdown                                 |
| 32    | Establish workload registration interfaces                  |
| 33    | Integrate application use cases                             |
| 34    | Integrate authoritative event consumption                   |
| 35    | Integrate shared Runtime when implemented                   |
| 36    | Establish resource governance                               |
| 37    | Verify local and offline hosting                            |
| 38    | Verify simultaneous Worker processes                        |
| 39    | Verify distributed ownership and failover                   |
| 40    | Integrate Store Move barriers                               |
| 41    | Establish protected operational observability               |
| 42    | Verify protocol and storage compatibility                   |
| 43    | Complete crash-injection verification                       |
| 44    | Complete scalability benchmarks                             |
| 45    | Complete per-component design documentation                 |
| 46    | Validate machine-readable specifications                    |
| 47    | Complete security and financial boundary verification       |
| 48    | Conduct D4 design readiness assessment                      |

Implementation shall proceed dependency-first.

The existing working application must not be replaced with nonfunctional placeholders while awaiting the shared Runtime.

### PART XIX — D4 READINESS AND PRODUCTION ACCEPTANCE

### 134\. D4 design readiness gates

### Worker D4 assessment

0/24

### 0%

Complete repository and ADR discovery

Existing Worker files fully mapped

Automation execution contracts reconciled

Automation Hands contracts reconciled

Runtime ownership boundaries established

Database atomic claiming contract established

Occurrence and effect identity specified

Durable checkpoint semantics specified

Fencing and recovery ownership specified

Finalisation recovery specified

Scheduling and missed-occurrence semantics specified

Security and delegated authority reconciled

Organisation and Book scope established

Financial integrity boundaries established

Workload registration specified

Resource governance specified

Offline execution authority specified

Distributed and federation boundaries specified

Application coordination specified

Compatibility and migration specified

Machine-readable specifications validated

Per-component design documents completed

Acceptance tests traceable to requirements

Critical design contradictions resolved

Manual assessment checklist. Checking a requirement does not independently certify that it has been satisfied.

### 135\. Production acceptance

| Area                  | Required evidence                                   |
| --------------------- | --------------------------------------------------- |
| Build                 | Supported builds succeed                            |
| Safe Rust             | Authored code complies                              |
| Execution ownership   | Genuine concurrent claiming verified                |
| Fencing               | Stale workers cannot commit protected effects       |
| Financial integrity   | No duplicate authoritative postings                 |
| Idempotency           | Retries preserve logical effect identity            |
| Durability            | Accepted work survives supported failures           |
| Checkpoints           | Interrupted work safely resumes                     |
| Finalisation          | Outstanding obligations recover                     |
| Scheduling            | Recurrence and missed occurrences verified          |
| Security              | Execution authority verified                        |
| Isolation             | Cross-Book and cross-tenant execution prevented     |
| Offline operation     | Supported local execution verified                  |
| Distributed operation | Multi-instance guarantees verified                  |
| Recovery              | Crash-injection tests passed                        |
| Resources             | Bounded processing verified                         |
| Compatibility         | Existing supported clients and interfaces preserved |
| Deployment            | Supported production storage verified               |
| Testing               | Mandatory verification executed and passed          |

### 136\. Architectural freeze criteria

Worker shall not be architecturally frozen until every critical responsibility has an authoritative owner, existing execution interfaces have a migration path, unsafe recovery behaviour has an accepted correction, financial effect idempotency has a verifiable contract, and Runtime, Automation, Database and Security boundaries have been reconciled.

D4 design readiness must remain distinct from production implementation readiness.

### PART XX — FINAL ARCHITECTURE

### 137\. Vimbai application separation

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
│   │   ├── accounting/
│   │   ├── automation/
│   │   ├── workflow/
│   │   ├── security/
│   │   └── ...
│   │
│   ├── platform/
│   │   ├── events/
│   │   ├── offline-sync/
│   │   ├── notifications/
│   │   ├── identity/
│   │   ├── tenancy/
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
    ├── sync-server/
    ├── store-move/
    └── worker/
```

### 138\. Expected final capabilities

Powerful background processing

Financial, commercial, administrative and infrastructure workloads.

Financial correctness

Authoritative effect identity, durable checkpoints and safe recovery.

Distributed execution

Independent Worker instances with authoritative ownership and fencing.

Offline independence

Local processing without mandatory internet access.

Zero-trust execution

Verified service identity, delegated authority and scope isolation.

Resilience

Recoverable failures, interruption handling and controlled finalisation.

Resource awareness

Support for constrained devices and enterprise infrastructure.

Extensibility

New registered workloads without rewriting the application.

### 139\. Repository evidence

The design is grounded in the following repository resources at commit `6775827a6a4edfdd30afdd85801a1ef8613338e4`.

| Repository resource       | Inspection status                                   |
| ------------------------- | --------------------------------------------------- |
| Worker directory          | Complete recursive listing                          |
| Cargo.toml                | Completely read                                     |
| src/main.rs               | Completely read                                     |
| src/lib.rs                | All ranges requested; part of test output truncated |
| tests/deployment_store.rs | Completely read                                     |
| tests/offline.rs          | Completely read                                     |
| Automation                | Directory structure verified                        |
| Automation Hands          | Directory structure verified                        |
| Events                    | Directory structure verified                        |
| Runtime                   | Design-only structure verified                      |

### 140\. Completion summary

Existing application files inspected

### 5/5

Design sections

### 140

Normative invariants

### 70

Implementation phases

### 48

Acceptance scenarios

### 30

D4 certificationPending

Outstanding work and limitations: The existing Worker application was inspected, including its production execution logic. Part of the library's test output was truncated during retrieval. Supporting component directory structures were verified, but their complete implementation and design contracts, applicable ADRs, repository-wide engineering instructions and open pull requests still require reconciliation.

The expanded directory structure, workload registration, execution ownership, fencing, checkpoint integration and distributed hosting are proposed architectural decisions. The individual supporting documents have been specified but not separately authored. No repository files have been modified, and no tests have been executed.

The most urgent correction is the existing unfinished-run resumption mechanism, followed by durable financial effect idempotency and recoverable finalisation.

The final architectural principle shall remain:

Worker hosts background work. Runtime governs execution. Automation governs automation rules. Application orchestrates business operations. Security governs authority. Database governs persistence. Ledger Core governs financial recording and integrity.

Vimbai shall have one authoritative implementation of each responsibility, regardless of whether an operation originates from API Server, Local Runtime, Sync Server or Worker.


---

## Candidate 106: source-anchored implementation readiness

# Ownership

This file owns worker deployment and scheduled effect lifecycle.

# Does not own

This file does not own identity authentication, actor permissions, custody or authoritative posting.

# Invariants

Observed pinned source `rust/apps/worker/src/lib.rs:53` (`pub fn run_id(rule_id: &str, due_at: f64) -> String {`): The worker declares a helper deriving run identity from a rule and due time.

Revision 50 source observation at 2187ba166dcc (blob ac0d6fcca490ed2b9e1dbfbc0b7008836d534c90): Worker deployment and durable effect logic are distinct.

Proposed readiness behavior: Drain/invalidate previous writer epoch before admitting successor; preserve in-flight original IDs.

Revision 40 source observation at 2187ba166dcc (blob ac0d6fcca490ed2b9e1dbfbc0b7008836d534c90): The worker binary ticks a selectable store and library-owned schedule.
Proposed protected behavior: Readiness must identify actual backend qualification and fencing support; process running is not workload completion.

Reconciliation rule: Preserve scheduled rule reference and requested occurrence identity separately from independently observed run result; deriving identity cannot establish execution.

# Integration

```text
authorized scheduled execution and event delivery
   ↓
scoped execution, evidence and delivery
   ↓
authorized Book, service and domain consumers
```

# Scalability

No semantic limit is imposed on eligible scopes, occurrences or event records. Use explicit memory and work budgets.

# Determinism

Freeze effective and recorded cuts, units, source versions and stable ordering.

# Resource safety

Use bounded native Safe Rust concurrency and no external waits under write locks.

# Errors

Distinguish unknown effect, stale revision, conflicting operation key, incomplete evidence and refusal.

# Serialization

Record deployment role, actual artifact/config generations, target profile, cutoff and typed evidence independently. Redact secrets and protected identifiers.

Versioned scoped identifiers and revisions; encode operation identity, attempt identity and proof type separately. Preserve missing and unknown states without materializing protected payloads in logs.

# Testing

File-specific proposed acceptance (NotRun): Given mock rule R at occurrence T with computed run ID but no observed completion record, show occurrence identity and unresolved run rather than completed execution.

Proposed acceptance IDs DR05, DR06 in PROFILE-ACCEPTANCE.md. These cases are NotRun.

Proposed acceptance IDs RQ01, RQ03, RQ06, RQ09 in PROFILE-ACCEPTANCE.md. These cases are NotRun.


---

[Original pinned companion retained verbatim above.]

---

## Revision 40: protected scheduled operations

**Keys and clocks.** Occurrence key = canonical length-framed tuple (scope, rule ID, intended UTC instant, calendar/fold slot where applicable); a scheduled action is keyed by (occurrence, immutable step ID, effect kind). Freeze rule bytes, their digest, timezone database revision, approval scope and catch-up policy on first successful claim. Editing a rule cannot create a second occurrence at the same key or mutate an in-flight occurrence. Store integer time with explicit unit and checked conversion; if a predecessor instant cannot be reconstructed unambiguously from legacy floats, preserve its legacy ID and fence that rule pending reviewed mapping. For monthly runs choose a pinned calendar boundary and DST policy; catch-up is explicitly Skip, All (paged) or Latest, and skipped intervals get a recorded decision. Lease deadlines use trusted store time, not a client wall clock.

**Claim and execution.** Atomic compare-and-write from Scheduled to Leased records effective epoch, lease expiry, immutable revision and owner identity. Subsequent resume after expiry increments the epoch; check that epoch and current permission at the owner effect write, not merely when a worker dequeues. If store cannot uphold conditional atomicity, reject protected distributed work before dispatch; isolated offline single-writer mode needs its own restart evidence. Each step records Prepared, Dispatched, Confirmed, Refused or Unknown; Unknown can only advance via scoped owner investigation, retry with the same key under owner idempotency, or an explicitly reviewed decision. A run can complete only when every required step has qualified terminal outcome; do not count local status, broker ACK or handler return string as proof of external mutation. Persist observation/checkpoint and occurrence advancement at one qualified boundary or use an outbox with cursor on original operation identity. Never rely on request claim retention as sole deduplication for finance effects.

**Limits and cancellation.** Page a pinned eligible set by scoped stable cursor; bound each worker’s admitted work by bytes, time and in-flight count, and schedule round-robin across authorized scopes with aging. Backpressure produces explicit Deferred, not dropped work. Release permits after checkpoint and do not hold locks across remote I/O. Stop dispatching on cancellation, reconcile already-issued work, then record terminal result with independent action receipts. Legacy aliases, asserted status and due IDs stay readable. Qualify compare-and-write, restart, ownership switching, lost response and unconfigured backend separately using RQ01–RQ10; no compatibility success alone qualifies protected mode.

**Status:** design specification. It is not evidence that anything described here is implemented.

### VIMBAI RUNTIME

### Consolidated universal execution infrastructure — comprehensive design specification

This specification consolidates the entire runtime discussion, including concurrency, parallelism, distributed computing, federation, resilience, self-healing, adaptive execution, resource management, security, operational intelligence and long-term technological independence.

The design shall expand Vimbai's existing local runtime into reusable execution infrastructure without creating another ledger, accounting engine, database engine or security policy engine.

| Property                | Specification                                         |
| ----------------------- | ----------------------------------------------------- |
| Proposed crate          | rust/crates/platform/runtime/                         |
| Proposed package        | vimbai_runtime                                        |
| Existing application    | rust/apps/local-runtime/                              |
| Classification          | Shared execution infrastructure                       |
| Language                | Safe Rust                                             |
| Architecture            | Modular, adaptive, distributed, offline-first         |
| Deployment scope        | Single device through global federated infrastructure |
| Design readiness target | D4                                                    |
| Financial authority     | Existing ledger and financial components              |
| Implementation strategy | Expand existing architecture, preserve compatibility  |

### 1\. Repository discovery and existing implementation

The Repository Manager has confirmed the following repository snapshot:

* Repository: `Benwellonedge28/Vimbai`

* Commit: `f72644703b05d63de227bd91e0d09646a72826ba`

* Existing local runtime: present.

* `rust/crates/platform/runtime/`: does not exist at this commit.

The new runtime crate must therefore be developed by extracting and expanding the existing local runtime, not by pretending that an independent runtime library already exists.

### 1.1 Existing directory

```text
rust/apps/local-runtime/
├── Cargo.toml
├── src/
│   └── main.rs
└── tests/
    └── offline.rs
```

| Existing file    | Verified size |
| ---------------- | ------------- |
| Cargo.toml       | 755 bytes     |
| src/main.rs      | 9,479 bytes   |
| tests/offline.rs | 21,779 bytes  |

The existing executable and its compatibility contracts must be preserved during migration.

### 1.2 Verified implementation and architectural constraints

The existing implementation uses:

| Component           | Verified repository implementation               |
| ------------------- | ------------------------------------------------ |
| Executable          | vimbai-local                                     |
| Cargo package       | vimbai_local                                     |
| Async executor      | Tokio multithreaded runtime                      |
| HTTP interface      | Axum                                             |
| Gateway             | vimbai_gateway                                   |
| Application entry   | api::router()                                    |
| Workload governance | api::governed()                                  |
| Local persistence   | SQLite                                           |
| Authentication      | Existing identity and JWT integration            |
| Deployment profiles | core, full                                       |
| Default binding     | Loopback, port 8000                              |
| Configuration       | Command-line arguments and environment variables |
| Verification        | Existing offline integration tests               |

Further inspection establishes two particularly important existing mechanisms:

`rust/apps/api-server/src/limits.rs`

Already implements configurable concurrency admission using Tokio semaphores and request deadlines. Its current defaults are 256 concurrent requests and a 30-second timeout.

The runtime must consolidate and extend this mechanism rather than introduce a competing request admission system.

`rust/apps/api-server/src/idempotency.rs`

Already implements request-level idempotency claims, request fingerprints, recorded responses and duplicate-request handling.

The runtime must integrate with this mechanism and authoritative financial operation identities. It must not implement a second financial idempotency engine.

### 1.3 Binding architectural decisions

The repository documentation index identifies the following relevant decisions:

| ADR     | Runtime implication                                             |
| ------- | --------------------------------------------------------------- |
| ADR-001 | Safe Rust backend                                               |
| ADR-002 | Ledger core remains the sole posting authority                  |
| ADR-004 | Preserve established API contracts                              |
| ADR-006 | Developer platform remains deferred                             |
| ADR-007 | Preserve PostgreSQL and device SQLite architecture              |
| ADR-009 | Posting authority remains store-free                            |
| ADR-010 | Organisation and Book ownership rules remain authoritative      |
| ADR-011 | Coordinate existing numbered schema migrations                  |
| ADR-013 | Autonomous Books and continuously available financial views     |
| ADR-014 | Business-specific behaviour must remain configurable data       |
| ADR-016 | Preserve established rule execution and clock-driven processing |

The runtime specification shall not override these decisions. Any architectural conflict must be resolved through the repository's governance process.

### Repository evidence

* [Workspace manifest](https://github.com/Benwellonedge28/Vimbai/blob/f72644703b05d63de227bd91e0d09646a72826ba/rust/Cargo.toml)

* [Existing local runtime](https://github.com/Benwellonedge28/Vimbai/tree/f72644703b05d63de227bd91e0d09646a72826ba/rust/apps/local-runtime)

* [Existing workload limits](https://github.com/Benwellonedge28/Vimbai/blob/f72644703b05d63de227bd91e0d09646a72826ba/rust/apps/api-server/src/limits.rs)

* [Existing idempotency mechanism](https://github.com/Benwellonedge28/Vimbai/blob/f72644703b05d63de227bd91e0d09646a72826ba/rust/apps/api-server/src/idempotency.rs)

* [Repository governance](https://github.com/Benwellonedge28/Vimbai/blob/f72644703b05d63de227bd91e0d09646a72826ba/AGENTS.md)

* [Documentation and architectural decisions](https://github.com/Benwellonedge28/Vimbai/blob/f72644703b05d63de227bd91e0d09646a72826ba/docs/README.md)

### 1.4 Additional verified component ownership

Inspection of the worker, synchronisation server, event service, database adapter, automation engine and ledger kernel establishes the following:

| Existing component     | Verified responsibility                                                             |
| ---------------------- | ----------------------------------------------------------------------------------- |
| apps/worker/           | Periodic execution of existing automation workloads                                 |
| apps/sync-server/      | Narrow synchronisation surface using shared handlers                                |
| platform/offline-sync/ | Book synchronisation and conflict handling                                          |
| platform/events/       | Event publication, subscriptions, sockets, delivery tracking and broker integration |
| domains/automation/    | Automation rules, tasks, execution history and state transitions                    |
| adapters/database/     | Storage selection, SQLite, PostgreSQL, migrations and record access                 |
| kernel/ledger-core/    | Double-entry validation, hash-chain integrity and reversal invariants               |

These components must remain authoritative.

In particular, the existing event service already contains a broker mechanism for communicating across deployment pods. The runtime must not create another event broker.

### PART I — FOUNDATIONAL ARCHITECTURE

### 2\. Institutional purpose

Vimbai Runtime shall become universal execution infrastructure capable of supporting:

* Individuals and households.

* Communities and sole traders.

* Small, medium and multinational businesses.

* Financial institutions.

* Non-profit organisations.

* Governments and public institutions.

* International organisations.

* Independently hosted and federated financial systems.

The same foundational architecture shall support one offline device and large distributed deployments without requiring different financial engines.

The runtime shall remain independent of mandatory central infrastructure, proprietary cloud services and unnecessary operating-system assumptions.

### 3\. Fundamental architectural principles

| Principle              | Mandatory requirement                                   |
| ---------------------- | ------------------------------------------------------- |
| Safe Rust              | No unsafe code within the runtime crate                 |
| Offline-first          | Supported local operations require no internet          |
| Sovereignty            | Independently deployable                                |
| Modularity             | Independently maintainable subsystems                   |
| Concurrency            | Independent workloads execute concurrently              |
| Parallelism            | Eligible computation uses available processing capacity |
| Distribution           | Eligible workloads execute across authorised nodes      |
| Resilience             | Failures are contained and recoverable                  |
| Security               | Authoritative security decisions are enforced           |
| Financial correctness  | Runtime cannot weaken ledger invariants                 |
| Portability            | Platform-specific behaviour is abstracted               |
| Resource awareness     | Execution adapts to available hardware                  |
| Energy efficiency      | Avoid unnecessary power consumption                     |
| Extensibility          | New services do not require runtime redesign            |
| Verifiability          | Guarantees require measurable evidence                  |
| Privacy                | No unnecessary information disclosure                   |
| Database neutrality    | Storage accessed through authoritative interfaces       |
| Determinism            | Required financial execution semantics are preserved    |
| Backward compatibility | Existing contracts are preserved or explicitly migrated |
| Long-term independence | Replaceable infrastructure dependencies                 |

### 4\. Architectural placement

User interfaces

Flutter · Desktop · Mobile · Web · CLI

Local runtime

API server

Sync server

Worker

### Vimbai Runtime

Execution and concurrency

Distributed scheduling and coordination

Adaptive resources and performance

Resilience and operational continuity

Lifecycle and operational control

Security enforcement integration

Injected application and service interfaces

Ledger kernel

Financial domains

Calculation engines

Platform services

Storage adapters

Security services

The executables shall become composition roots. They shall supply concrete service implementations to the runtime.

The runtime shall not depend on the API server executable package, avoiding circular dependencies when the API server itself adopts the shared runtime.

### 5\. Non-duplication and ownership matrix

| Responsibility            | Authoritative owner                                          | Runtime role                       |
| ------------------------- | ------------------------------------------------------------ | ---------------------------------- |
| Financial posting         | kernel/ledger-core/                                          | Execution coordination             |
| Ledger reading services   | kernel/ledger-services/                                      | Invocation                         |
| Exact monetary arithmetic | common/                                                      | Preserve values                    |
| Accounting principles     | domains/accounting/                                          | Execute operations                 |
| Financial reports         | Reporting and accounting components                          | Schedule processing                |
| Business workflows        | Application and workflow components                          | Execute supplied graphs            |
| Automation rules          | domains/automation/                                          | Clock and execution infrastructure |
| Identity                  | Existing identity components                                 | Context binding                    |
| RBAC                      | platform/access-control/rbac/                                | Decision enforcement               |
| ABAC                      | platform/access-control/abac/                                | Decision enforcement               |
| Security policy           | domains/security/                                            | Enforcement integration            |
| Tenancy                   | platform/tenancy/                                            | Execution isolation                |
| Storage                   | adapters/database/                                           | Lifecycle coordination             |
| Schema migrations         | Database adapter                                             | Operational coordination           |
| Events                    | platform/events/                                             | Consumer supervision               |
| Synchronisation           | platform/offline-sync/                                       | Execution scheduling               |
| Notifications             | platform/notifications/                                      | Workload coordination              |
| Gateway                   | adapters/gateway/                                            | Listener lifecycle                 |
| Financial intelligence    | Intelligence components                                      | Resource allocation                |
| OCR and multimodal        | Multimodal domain                                            | Streaming execution                |
| Monetisation              | Authoritative monetisation component                         | Entitlement enforcement            |
| Audit                     | Audit components                                             | Supply operational evidence        |
| API idempotency           | Existing API mechanism and authoritative operation contracts | Safe retry coordination            |

### PART II — COMPREHENSIVE DIRECTORY STRUCTURE

### 6\. Workspace structure

```text
rust/
├── Cargo.toml
├── Cargo.lock
├── apps/
│   ├── local-runtime/
│   ├── api-server/
│   ├── sync-server/
│   ├── worker/
│   └── store-move/
└── crates/
    ├── common/
    ├── kernel/
    ├── application/
    ├── domains/
    ├── calculations/
    ├── platform/
    │   └── runtime/
    └── adapters/
```

All runtime library paths below are proposed additions.

### 7\. Runtime root structure

```text
rust/crates/platform/runtime/
├── Cargo.toml
├── AGENTS.md
├── README.md
├── DESIGN.md
├── CHANGELOG.md
├── contracts/
├── profiles/
├── docs/
├── src/
├── tests/
├── benches/
└── examples/
```

### 8\. Complete source directory structure

The following structure consolidates overlapping proposals from the previous discussions into single ownership boundaries.

### 8.1 Foundation, configuration and bootstrap

```text
src/
├── lib.rs
├── runtime.rs
├── error.rs
├── result.rs
│
├── foundation/
│   ├── mod.rs
│   ├── identifiers.rs
│   ├── context.rs
│   ├── invariants.rs
│   ├── version.rs
│   ├── cancellation.rs
│   └── time/
│       ├── mod.rs
│       ├── clock.rs
│       ├── monotonic.rs
│       ├── wall_clock.rs
│       ├── deadline.rs
│       ├── clock_drift.rs
│       ├── uncertainty.rs
│       └── discontinuity.rs
│
├── configuration/
│   ├── mod.rs
│   ├── model.rs
│   ├── loader.rs
│   ├── validation.rs
│   ├── precedence.rs
│   ├── defaults.rs
│   ├── reload.rs
│   ├── migration.rs
│   └── sources/
│       ├── mod.rs
│       ├── file.rs
│       ├── environment.rs
│       └── injected.rs
│
├── bootstrap/
│   ├── mod.rs
│   ├── builder.rs
│   ├── preflight.rs
│   ├── dependency_graph.rs
│   ├── initialisation.rs
│   ├── readiness.rs
│   └── rollback.rs
│
├── lifecycle/
│   ├── mod.rs
│   ├── state.rs
│   ├── transition.rs
│   ├── startup.rs
│   ├── suspend.rs
│   ├── resume.rs
│   ├── restart.rs
│   └── termination.rs
│
└── instances/
    ├── mod.rs
    ├── identity.rs
    ├── registry.rs
    ├── builder.rs
    ├── isolation.rs
    ├── shared_resources.rs
    ├── ownership_validation.rs
    └── lifecycle_binding.rs
```

### 8.2 Services, capabilities and deployment profiles

```text
src/
├── services/
│   ├── mod.rs
│   ├── contract.rs
│   ├── descriptor.rs
│   ├── registry.rs
│   ├── dependencies.rs
│   ├── handles.rs
│   ├── activation.rs
│   ├── deactivation.rs
│   └── compatibility.rs
│
├── capabilities/
│   ├── mod.rs
│   ├── manifest.rs
│   ├── registry.rs
│   ├── discovery.rs
│   ├── resolution.rs
│   ├── requirements.rs
│   ├── negotiation.rs
│   └── validation.rs
│
└── profiles/
    ├── mod.rs
    ├── definition.rs
    ├── resolver.rs
    ├── validation.rs
    ├── activation.rs
    └── migration.rs
```

### 8.3 Execution infrastructure

```text
src/execution/
├── mod.rs
├── executor.rs
├── contract.rs
├── task.rs
├── workload.rs
├── dispatch.rs
├── outcome.rs
│
├── semantics/
│   ├── mod.rs
│   ├── guarantees.rs
│   ├── delivery.rs
│   ├── ordering.rs
│   ├── cancellation.rs
│   ├── completion.rs
│   ├── visibility.rs
│   ├── retry.rs
│   └── uncertain_outcomes.rs
│
├── graph/
│   ├── mod.rs
│   ├── directed_graph.rs
│   ├── dependency_resolution.rs
│   ├── cycle_detection.rs
│   ├── execution_plan.rs
│   ├── parallel_stages.rs
│   ├── failure_propagation.rs
│   ├── incremental_execution.rs
│   └── validation.rs
│
├── modes/
│   ├── mod.rs
│   ├── interactive.rs
│   ├── background.rs
│   ├── batch.rs
│   ├── streaming.rs
│   ├── realtime.rs
│   ├── deferred.rs
│   ├── scheduled.rs
│   ├── distributed.rs
│   ├── embedded.rs
│   └── maintenance.rs
│
├── backends/
│   ├── mod.rs
│   ├── contract.rs
│   ├── tokio.rs
│   ├── embedded.rs
│   └── deterministic_test.rs
│
├── blocking/
│   ├── mod.rs
│   ├── pool.rs
│   ├── admission.rs
│   └── cancellation.rs
│
└── long_running/
    ├── mod.rs
    ├── progress.rs
    ├── interruption.rs
    ├── resumability.rs
    ├── resource_renewal.rs
    └── completion.rs
```

### 8.4 Advanced concurrency and parallelism

```text
src/concurrency/
├── mod.rs
├── coordination.rs
├── permits.rs
├── ordering.rs
├── contention.rs
├── deadlock_diagnostics.rs
│
├── structured/
│   ├── mod.rs
│   ├── task_groups.rs
│   ├── task_scope.rs
│   ├── task_ownership.rs
│   ├── cancellation_tree.rs
│   └── task_completion.rs
│
├── parallelism/
│   ├── mod.rs
│   ├── adaptive_workers.rs
│   ├── partitioning.rs
│   ├── workload_balancing.rs
│   ├── work_stealing.rs
│   ├── cooperative_execution.rs
│   └── preemption.rs
│
├── synchronisation/
│   ├── mod.rs
│   ├── barriers.rs
│   ├── coordination.rs
│   ├── lock_ordering.rs
│   └── execution_fencing.rs
│
└── fairness/
    ├── mod.rs
    ├── starvation.rs
    ├── priority_inversion.rs
    └── scope_fairness.rs
```

### 8.5 Scheduling, admission and flow control

```text
src/scheduling/
├── mod.rs
├── scheduler.rs
├── policy.rs
├── priority.rs
├── deadlines.rs
├── deferred.rs
├── periodic.rs
├── dependency_order.rs
├── workload_classes.rs
│
├── admission/
│   ├── mod.rs
│   ├── controller.rs
│   ├── eligibility.rs
│   ├── resource_gate.rs
│   ├── concurrency_gate.rs
│   └── rejection.rs
│
├── queues/
│   ├── mod.rs
│   ├── bounded.rs
│   ├── priority.rs
│   ├── tenant.rs
│   ├── delayed.rs
│   └── dispatch.rs
│
├── flow_control/
│   ├── mod.rs
│   ├── backpressure.rs
│   ├── demand_tracking.rs
│   ├── congestion_detection.rs
│   ├── adaptive_rate.rs
│   ├── credit_based.rs
│   ├── queue_pressure.rs
│   ├── producer_control.rs
│   └── consumer_control.rs
│
└── quality_of_service/
    ├── mod.rs
    ├── quotas.rs
    ├── fairness_binding.rs
    ├── rate_control.rs
    ├── latency_classes.rs
    └── service_objectives.rs
```

### 8.6 Streaming infrastructure

```text
src/streaming/
├── mod.rs
├── contract.rs
├── pipeline.rs
├── stages.rs
├── partitioning.rs
├── buffering.rs
├── flow_control_binding.rs
├── cancellation.rs
├── checkpoint_binding.rs
├── resource_binding.rs
├── recovery.rs
└── completion.rs
```

### 8.7 Durable workload execution

```text
src/durable_execution/
├── mod.rs
├── workload_identity.rs
├── execution_state.rs
├── queue_binding.rs
├── checkpoint_binding.rs
├── execution_lease.rs
├── fencing.rs
├── acknowledgement.rs
├── retry_classification.rs
├── cancellation.rs
├── uncertain_outcome.rs
├── reconciliation.rs
├── interrupted_execution.rs
└── recovery_binding.rs
```

### 8.8 Resource management and hardware awareness

```text
src/resources/
├── mod.rs
├── manager.rs
├── inventory.rs
├── allocation.rs
├── accounting.rs
├── pressure.rs
├── reclamation.rs
│
├── discovery/
│   ├── mod.rs
│   ├── cpu.rs
│   ├── memory.rs
│   ├── storage.rs
│   ├── network.rs
│   ├── power.rs
│   ├── thermal.rs
│   ├── accelerators.rs
│   └── virtualisation.rs
│
├── topology/
│   ├── mod.rs
│   ├── processor.rs
│   ├── memory.rs
│   ├── numa.rs
│   └── device_affinity.rs
│
├── budgets/
│   ├── mod.rs
│   ├── cpu.rs
│   ├── memory.rs
│   ├── storage.rs
│   ├── bandwidth.rs
│   ├── energy.rs
│   ├── concurrency.rs
│   └── tenant.rs
│
├── memory/
│   ├── mod.rs
│   ├── accounting.rs
│   ├── allocation_policy.rs
│   ├── pressure.rs
│   ├── reclamation.rs
│   ├── streaming.rs
│   ├── spill_coordination.rs
│   └── exhaustion_protection.rs
│
├── heterogeneous/
│   ├── mod.rs
│   ├── capability_model.rs
│   ├── cpu_placement.rs
│   ├── accelerator_binding.rs
│   ├── device_selection.rs
│   ├── workload_compatibility.rs
│   ├── transfer_cost.rs
│   └── fallback.rs
│
└── energy/
    ├── mod.rs
    ├── power_state.rs
    ├── battery.rs
    ├── energy_budget.rs
    ├── thermal_policy.rs
    └── constrained_execution.rs
```

### 8.9 Performance and adaptive intelligence

```text
src/
├── performance/
│   ├── mod.rs
│   ├── profiling/
│   │   ├── mod.rs
│   │   ├── cpu.rs
│   │   ├── memory.rs
│   │   ├── latency.rs
│   │   ├── storage.rs
│   │   └── contention.rs
│   ├── optimisation/
│   │   ├── mod.rs
│   │   ├── workload_batching.rs
│   │   ├── task_coalescing.rs
│   │   ├── allocation_reduction.rs
│   │   └── execution_locality.rs
│   ├── throughput/
│   │   ├── mod.rs
│   │   ├── measurement.rs
│   │   ├── capacity.rs
│   │   └── bottlenecks.rs
│   └── predictability/
│       ├── mod.rs
│       ├── latency_budget.rs
│       ├── tail_latency.rs
│       ├── jitter.rs
│       ├── critical_path.rs
│       ├── noisy_neighbour.rs
│       └── regression.rs
│
└── adaptation/
    ├── mod.rs
    ├── controller.rs
    ├── feedback_loop.rs
    ├── workload_characterisation.rs
    ├── capacity_estimation.rs
    ├── capacity_forecasting.rs
    ├── anomaly_detection.rs
    ├── bottleneck_detection.rs
    ├── predictive_maintenance.rs
    ├── policy_selection.rs
    ├── self_tuning.rs
    ├── throttling.rs
    ├── stability_control.rs
    ├── safeguards.rs
    └── explanation.rs
```

### 8.10 Platform portability

```text
src/platform/
├── mod.rs
├── contract.rs
├── filesystem.rs
├── signals.rs
├── permissions.rs
├── process.rs
├── power_state.rs
├── platform_capabilities.rs
└── providers/
    ├── mod.rs
    ├── linux.rs
    ├── windows.rs
    ├── macos.rs
    ├── android.rs
    ├── ios.rs
    ├── container.rs
    └── constrained.rs
```

### 8.11 Isolation and supervision

```text
src/
├── isolation/
│   ├── mod.rs
│   ├── scope.rs
│   ├── boundaries.rs
│   ├── tenant.rs
│   ├── organisation.rs
│   ├── book.rs
│   ├── service.rs
│   ├── workload.rs
│   ├── instance.rs
│   ├── process.rs
│   ├── fault_domain.rs
│   └── resource_isolation.rs
│
└── supervision/
    ├── mod.rs
    ├── supervisor.rs
    ├── supervision_tree.rs
    ├── service_monitor.rs
    ├── heartbeat.rs
    ├── stalled_execution.rs
    ├── restart_policy.rs
    ├── restart_budget.rs
    ├── dependency_health.rs
    └── escalation.rs
```

### 8.12 Comprehensive resilience

```text
src/resilience/
├── mod.rs
├── policy.rs
├── failure.rs
├── invariants.rs
│
├── detection/
│   ├── mod.rs
│   ├── failure_detection.rs
│   ├── dependency_failure.rs
│   ├── resource_exhaustion.rs
│   └── early_warning.rs
│
├── containment/
│   ├── mod.rs
│   ├── bulkhead.rs
│   ├── circuit_breaker.rs
│   ├── fault_boundary.rs
│   ├── blast_radius.rs
│   ├── quarantine.rs
│   └── cascading_failure.rs
│
├── self_healing/
│   ├── mod.rs
│   ├── controller.rs
│   ├── diagnosis.rs
│   ├── remediation.rs
│   ├── restart_binding.rs
│   ├── verification.rs
│   └── escalation.rs
│
├── retry/
│   ├── mod.rs
│   ├── classification.rs
│   ├── policy.rs
│   ├── backoff.rs
│   ├── jitter.rs
│   ├── retry_budget.rs
│   └── reconciliation_binding.rs
│
├── degradation/
│   ├── mod.rs
│   ├── graceful.rs
│   ├── progressive.rs
│   ├── capability_reduction.rs
│   ├── read_only.rs
│   ├── emergency_mode.rs
│   └── restoration.rs
│
├── overload/
│   ├── mod.rs
│   ├── admission_binding.rs
│   ├── load_shedding.rs
│   ├── congestion_binding.rs
│   ├── runaway_tasks.rs
│   └── recovery.rs
│
└── continuity/
    ├── mod.rs
    ├── operational.rs
    ├── financial_binding.rs
    ├── offline.rs
    ├── power_loss.rs
    └── continuity_plan.rs
```

### 8.13 Recovery, availability and disaster recovery

```text
src/
├── recovery/
│   ├── mod.rs
│   ├── coordinator.rs
│   ├── crash_detection.rs
│   ├── restart_plan.rs
│   ├── checkpoint_binding.rs
│   ├── reconciliation.rs
│   ├── quarantine_binding.rs
│   ├── integrity_binding.rs
│   └── verification.rs
│
└── availability/
    ├── mod.rs
    ├── health_aggregation.rs
    ├── dependency_availability.rs
    ├── redundancy.rs
    ├── failover_binding.rs
    ├── continuity_planning.rs
    └── disaster_recovery/
        ├── mod.rs
        ├── recovery_plan.rs
        ├── recovery_objectives.rs
        ├── backup_binding.rs
        ├── restore_binding.rs
        ├── regional_failure.rs
        ├── recovery_verification.rs
        └── continuity_testing.rs
```

### 8.14 Persistence and networking

```text
src/
├── persistence/
│   ├── mod.rs
│   ├── store_lifecycle.rs
│   ├── readiness.rs
│   ├── ownership.rs
│   ├── durability_gate.rs
│   ├── storage_pressure.rs
│   ├── backup_coordination.rs
│   ├── restore_coordination.rs
│   └── migration_binding.rs
│
└── networking/
    ├── mod.rs
    ├── connectivity.rs
    ├── listener_lifecycle.rs
    ├── gateway_binding.rs
    ├── connection_budget.rs
    ├── transport_health.rs
    └── network_policy_binding.rs
```

### 8.15 Comprehensive distributed execution

```text
src/distributed/
├── mod.rs
├── context.rs
├── error.rs
├── invariants.rs
│
├── topology/
│   ├── mod.rs
│   ├── graph.rs
│   ├── region.rs
│   ├── zone.rs
│   ├── cluster.rs
│   ├── node.rs
│   └── fault_domain.rs
│
├── discovery/
│   ├── mod.rs
│   ├── node_discovery.rs
│   ├── service_discovery.rs
│   ├── capability_discovery.rs
│   └── provider.rs
│
├── membership/
│   ├── mod.rs
│   ├── registry_binding.rs
│   ├── admission.rs
│   ├── departure.rs
│   ├── heartbeat.rs
│   ├── health.rs
│   └── failure_detection.rs
│
├── coordination/
│   ├── mod.rs
│   ├── provider.rs
│   ├── leadership_binding.rs
│   ├── quorum_binding.rs
│   ├── consensus_binding.rs
│   ├── leases.rs
│   ├── fencing.rs
│   └── coordination_epoch.rs
│
├── execution/
│   ├── mod.rs
│   ├── remote_execution.rs
│   ├── task_dispatch.rs
│   ├── task_identity.rs
│   ├── task_ownership.rs
│   ├── result_collection.rs
│   ├── cancellation.rs
│   └── outcome_reconciliation.rs
│
├── scheduling/
│   ├── mod.rs
│   ├── scheduler.rs
│   ├── workload_placement.rs
│   ├── affinity.rs
│   ├── anti_affinity.rs
│   ├── locality_binding.rs
│   ├── fairness.rs
│   └── resource_reservation.rs
│
├── partitioning/
│   ├── mod.rs
│   ├── workload_partition.rs
│   ├── organisation_partition.rs
│   ├── book_partition.rs
│   ├── assignment.rs
│   └── rebalancing.rs
│
├── load_balancing/
│   ├── mod.rs
│   ├── capacity.rs
│   ├── distribution.rs
│   ├── adaptive.rs
│   ├── overload_detection.rs
│   └── work_stealing.rs
│
├── scaling/
│   ├── mod.rs
│   ├── horizontal.rs
│   ├── vertical.rs
│   ├── capacity_planning.rs
│   ├── scaling_policy.rs
│   ├── scale_out.rs
│   ├── scale_in.rs
│   └── rebalancing.rs
│
├── communication/
│   ├── mod.rs
│   ├── transport_binding.rs
│   ├── message_envelope.rs
│   ├── request_correlation.rs
│   ├── delivery_tracking.rs
│   ├── flow_control.rs
│   └── protocol_negotiation.rs
│
├── consistency/
│   ├── mod.rs
│   ├── requirements.rs
│   ├── provider_binding.rs
│   ├── commit_visibility.rs
│   ├── freshness.rs
│   └── uncertainty.rs
│
├── replication/
│   ├── mod.rs
│   ├── provider_binding.rs
│   ├── health.rs
│   ├── progress.rs
│   └── recovery_coordination.rs
│
├── network_partitions/
│   ├── mod.rs
│   ├── detection.rs
│   ├── isolation.rs
│   ├── split_brain_protection.rs
│   ├── disconnected_execution.rs
│   ├── reconnection.rs
│   └── reconciliation_binding.rs
│
├── failover/
│   ├── mod.rs
│   ├── detection.rs
│   ├── eligibility.rs
│   ├── workload_reassignment.rs
│   ├── ownership_transfer.rs
│   ├── failback.rs
│   └── verification.rs
│
├── federation/
│   ├── mod.rs
│   ├── peer_discovery.rs
│   ├── peer_registry.rs
│   ├── capability_exchange.rs
│   ├── federation_contract.rs
│   ├── trust_binding.rs
│   ├── sovereignty.rs
│   ├── interoperability.rs
│   └── execution_boundary.rs
│
├── security/
│   ├── mod.rs
│   ├── node_identity_binding.rs
│   ├── mutual_authentication_binding.rs
│   ├── remote_authorisation.rs
│   ├── transport_security_binding.rs
│   ├── trust_boundary.rs
│   ├── replay_protection_binding.rs
│   └── quarantine.rs
│
├── locality/
│   ├── mod.rs
│   ├── data_residency_binding.rs
│   ├── jurisdiction_binding.rs
│   ├── placement_constraints.rs
│   └── sovereignty_verification.rs
│
├── time/
│   ├── mod.rs
│   ├── clock_uncertainty.rs
│   ├── causal_context.rs
│   └── deadline_propagation.rs
│
└── observability/
    ├── mod.rs
    ├── cluster_health.rs
    ├── node_metrics.rs
    ├── distributed_tracing.rs
    ├── workload_visibility.rs
    └── topology_snapshot.rs
```

### 8.16 Offline execution and synchronisation

```text
src/
├── offline/
│   ├── mod.rs
│   ├── mode.rs
│   ├── capability_gate.rs
│   ├── local_execution.rs
│   ├── deferred_work.rs
│   ├── disconnected_startup.rs
│   ├── credential_policy_binding.rs
│   └── reconnection.rs
│
└── synchronisation/
    ├── mod.rs
    ├── service_binding.rs
    ├── activation.rs
    ├── scheduling.rs
    ├── backpressure.rs
    ├── progress.rs
    └── recovery.rs
```

### 8.17 Security and privacy

```text
src/security/
├── mod.rs
├── context_binding.rs
├── enforcement.rs
├── admission_gate.rs
├── policy_binding.rs
├── entitlement_binding.rs
├── secret_provider.rs
├── secure_bootstrap.rs
├── revocation.rs
├── evidence.rs
│
├── protection/
│   ├── mod.rs
│   ├── execution_abuse.rs
│   ├── unsafe_configuration.rs
│   ├── exhaustion_binding.rs
│   ├── quarantine_binding.rs
│   └── dependency_trust.rs
│
└── privacy/
    ├── mod.rs
    ├── context_minimisation.rs
    ├── workload_visibility.rs
    ├── diagnostic_redaction.rs
    ├── locality_enforcement.rs
    ├── telemetry_control.rs
    ├── temporary_data_lifecycle.rs
    └── execution_boundary.rs
```

### 8.18 Operational governance and control plane

```text
src/
├── governance/
│   ├── mod.rs
│   ├── policy_binding.rs
│   ├── resource_authority.rs
│   ├── administrative_scope.rs
│   ├── configuration_approval.rs
│   ├── emergency_controls.rs
│   ├── change_evidence.rs
│   └── accountability.rs
│
└── control_plane/
    ├── mod.rs
    ├── instance_management.rs
    ├── service_management.rs
    ├── workload_management.rs
    ├── configuration_management.rs
    ├── capability_management.rs
    ├── health_management.rs
    ├── maintenance_management.rs
    └── administrative_enforcement.rs
```

### 8.19 Event coordination and real-time execution

```text
src/
├── events/
│   ├── mod.rs
│   ├── service_binding.rs
│   ├── consumer_lifecycle.rs
│   ├── dispatch.rs
│   ├── delivery_pressure.rs
│   └── recovery.rs
│
└── realtime/
    ├── mod.rs
    ├── execution_lane.rs
    ├── commit_notification.rs
    ├── projection_coordination.rs
    ├── freshness.rs
    ├── subscriptions_binding.rs
    └── consistency_gate.rs
```

### 8.20 Embedded execution and extensibility

```text
src/
├── embedded/
│   ├── mod.rs
│   ├── builder.rs
│   ├── handle.rs
│   ├── invocation.rs
│   ├── callbacks.rs
│   └── host_lifecycle.rs
│
└── extensions/
    ├── mod.rs
    ├── contract.rs
    ├── registration.rs
    ├── compatibility.rs
    ├── activation.rs
    └── isolation.rs
```

Extensions refer to approved internal service composition. They do not authorise implementation of the deferred public developer platform.

### 8.21 Compatibility, upgrades and maintenance

```text
src/
├── compatibility/
│   ├── mod.rs
│   ├── version.rs
│   ├── negotiation.rs
│   ├── legacy_configuration.rs
│   └── capability_mapping.rs
│
├── upgrades/
│   ├── mod.rs
│   ├── planner.rs
│   ├── preflight.rs
│   ├── quiescence.rs
│   ├── migration_coordination.rs
│   ├── activation.rs
│   ├── rollback.rs
│   ├── rolling_upgrade.rs
│   └── verification.rs
│
└── maintenance/
    ├── mod.rs
    ├── maintenance_windows.rs
    ├── workload_draining.rs
    ├── online_maintenance.rs
    ├── service_replacement.rs
    ├── compatibility_gate.rs
    ├── resource_reclamation.rs
    └── verification.rs
```

### 8.22 Simulation and reproducibility

```text
src/
├── simulation/
│   ├── mod.rs
│   ├── virtual_clock.rs
│   ├── virtual_resources.rs
│   ├── virtual_nodes.rs
│   ├── virtual_network.rs
│   ├── workload_simulation.rs
│   ├── failure_simulation.rs
│   ├── deployment_simulation.rs
│   └── scenario_verification.rs
│
└── reproducibility/
    ├── mod.rs
    ├── execution_manifest.rs
    ├── environment_snapshot.rs
    ├── version_binding.rs
    ├── deterministic_context.rs
    ├── replay_coordination.rs
    └── verification.rs
```

### 8.23 Assurance and supply-chain verification

```text
src/assurance/
├── mod.rs
├── activation_evidence.rs
├── conformance.rs
└── supply_chain/
    ├── mod.rs
    ├── artifact_identity.rs
    ├── integrity_binding.rs
    ├── signature_verification_binding.rs
    ├── provenance.rs
    ├── compatibility.rs
    ├── dependency_inventory.rs
    └── activation_policy.rs
```

### 8.24 Diagnostics and observability

```text
src/
├── diagnostics/
│   ├── mod.rs
│   ├── health.rs
│   ├── readiness.rs
│   ├── liveness.rs
│   ├── dependency_health.rs
│   ├── snapshots.rs
│   └── troubleshooting.rs
│
└── observability/
    ├── mod.rs
    ├── metrics.rs
    ├── tracing.rs
    ├── logging.rs
    ├── correlation.rs
    ├── redaction_binding.rs
    └── exporters.rs
```

### 8.25 Runtime invariant verification

```text
src/verification/
├── mod.rs
├── contract.rs
├── conformance.rs
└── invariants/
    ├── mod.rs
    ├── lifecycle.rs
    ├── execution.rs
    ├── concurrency.rs
    ├── scheduling.rs
    ├── isolation.rs
    ├── resources.rs
    ├── distributed.rs
    ├── security.rs
    ├── recovery.rs
    └── shutdown.rs
```

### 8.26 Graceful shutdown

```text
src/shutdown/
├── mod.rs
├── coordinator.rs
├── admission_stop.rs
├── draining.rs
├── checkpoint_binding.rs
├── flush.rs
├── termination.rs
└── outcome.rs
```

### PART III — FUNCTIONAL AND BEHAVIOURAL CONTRACTS

### 9\. Public runtime interface

The following names represent proposed public interfaces rather than currently implemented Rust APIs.

```rust
Runtime
RuntimeBuilder
RuntimeHandle
RuntimeConfig
RuntimeContext
RuntimeInstance
RuntimeProfile
RuntimeCapabilities
RuntimeState
RuntimeHealth
RuntimeError
RuntimeResult
WorkloadDescriptor
WorkloadHandle
WorkloadOutcome
ExecutionPolicy
ResourceBudget
ServiceDescriptor
ServiceHandle
RecoveryReport
ShutdownReport
```

The runtime shall provide typed interfaces for initialisation, workload admission, execution, cancellation, configuration, health inspection, suspension, resumption and termination.

Financial identifiers and monetary types must be reused from their authoritative crates.

### 10\. Runtime lifecycle

Created

Validating

Initialising

Recovering

Ready

Running

Degraded

Suspended

Draining

Recovery, resumption, failure and termination transitions must be explicitly validated.

Startup shall validate configuration, establish storage readiness, initialise security dependencies, resolve registered services, reconcile interrupted operations and publish readiness.

A process that has started is not necessarily ready to accept financial transactions.

### 11\. Configuration and dynamic capabilities

Configuration shall be instance-scoped, typed, versioned and validated.

Existing environment variables shall remain supported through compatibility adapters.

Runtime configuration must not rely permanently on mutating global environment state.

Configuration precedence shall be explicit:

```text
Explicit host configuration
    ↓
Command-line overrides
    ↓
Environment configuration
    ↓
Deployment configuration
    ↓
Profile defaults
    ↓
Safe built-in defaults
```

Mandatory security and financial constraints cannot be overridden by configuration.

The runtime shall discover available services through descriptors and capability manifests. Adding a new Book type, domain or internal service shall not require rewriting the runtime.

### 12\. Concurrency and parallel execution

Concurrency shall be foundational rather than an optional extension.

| Capability                  | Requirement                                   |
| --------------------------- | --------------------------------------------- |
| Asynchronous I/O            | Avoid unnecessary blocking                    |
| Structured concurrency      | Explicit task ownership                       |
| Multithreading              | Adaptive execution workers                    |
| Parallelism                 | Eligible computation across processors        |
| Organisation concurrency    | Independent execution scopes                  |
| Book concurrency            | Preserve authoritative transaction boundaries |
| Work stealing               | Redistribute eligible tasks                   |
| Cooperative cancellation    | Safe interruption                             |
| Blocking task isolation     | Protect asynchronous workers                  |
| Backpressure                | Bound queued work                             |
| Fairness                    | Prevent starvation                            |
| Deadlock diagnostics        | Detect operational contention                 |
| Priority inversion handling | Protect latency-sensitive work                |
| Distributed concurrency     | Coordinate eligible remote execution          |

The runtime shall not introduce a global financial lock.

Database transaction isolation and ledger concurrency invariants remain outside the runtime.

### 12.1 Workload execution graph

Parallel execution of independent post-commit work, where authorised by the application and domain contracts.

The runtime shall execute dependency graphs supplied by their owning components. It must not independently determine accounting workflow semantics.

### 13\. Execution semantics

| Outcome    | Meaning                                     |
| ---------- | ------------------------------------------- |
| Accepted   | Workload admitted                           |
| Deferred   | Execution postponed                         |
| Running    | Workload executing                          |
| Committed  | Authoritative financial commit confirmed    |
| Completed  | Required execution contract satisfied       |
| Rejected   | Workload refused                            |
| Cancelled  | Eligible execution stopped                  |
| Failed     | Known unsuccessful execution                |
| Uncertain  | Final authoritative outcome not established |
| Recovering | Reconciliation in progress                  |

A timeout must not be represented as proof that a financial operation failed.

The runtime shall distinguish at-most-once delivery, at-least-once delivery and effectively-once financial effects through authoritative idempotency.

Exactly-once distributed execution shall not be promised without supporting evidence.

### 14\. Resource management

The runtime shall dynamically discover and manage:

| Resource      | Management requirement                   |
| ------------- | ---------------------------------------- |
| CPU           | Adaptive execution capacity              |
| RAM           | Memory budgets and pressure              |
| Storage       | Capacity and I/O constraints             |
| Network       | Connectivity and bandwidth               |
| Battery       | Energy-aware execution                   |
| Thermal state | Safe workload throttling                 |
| Accelerators  | Eligible workload placement              |
| Containers    | Deployment resource constraints          |
| NUMA topology | Locality-aware execution where supported |

There must be no arbitrary fixed architectural limits on users, organisations, Books, workloads or nodes.

Actual execution must remain bounded through configurable budgets and available resources.

### 15\. Heterogeneous computing

The runtime shall support provider-based resource discovery for CPUs, GPUs, NPUs, FPGAs and authorised remote computation where available.

It shall not implement financial algorithms, accelerator kernels or AI models.

Workloads must declare hardware compatibility, numerical requirements, resource demands and permitted fallback behaviour.

Financial precision must not change merely because a different processor executes a calculation.

### 16\. Adaptive operational intelligence

Vimbai Runtime shall be capable of intelligent operational adaptation without requiring artificial intelligence.

| Condition           | Response                         |
| ------------------- | -------------------------------- |
| Low battery         | Defer optional processing        |
| Memory pressure     | Reduce eligible concurrency      |
| Storage latency     | Apply backpressure               |
| CPU saturation      | Adjust scheduling                |
| High temperature    | Throttle eligible computation    |
| Growing queues      | Rebalance workloads              |
| Service instability | Contain and investigate          |
| Idle hardware       | Execute eligible maintenance     |
| Network instability | Adapt synchronisation scheduling |
| Node failure        | Reassign eligible workloads      |

Adaptive decisions must be bounded, explainable, reversible and subject to authorised policies.

### 17\. Streaming and large-scale processing

Vimbai shall support incremental execution without loading entire datasets into memory.

Input stream

Bounded buffer

Parallel processing stages

Authoritative validation

Durable result or output stream

Backpressure, cancellation and resource limits apply throughout the pipeline.

This supports transaction imports, historical processing, OCR, multimodal data, synchronisation and large financial reports.

### 18\. Durable workloads

Long-running workloads shall support checkpoints, progress reporting, safe interruption and resumption.

Runtime workload records must remain operational records rather than an alternative financial ledger.

A restarted workload must reconcile any uncertain financial effects before repeating operations.

### PART IV — DISTRIBUTED AND FEDERATED INFRASTRUCTURE

### 19\. Distributed execution

Vimbai shall support independently administered deployments and coordinated execution across authorised nodes.

Independent deployments communicate through authorised interfaces without requiring a universal central coordinator.

### Distributed requirements

| Capability              | Requirement                                   |
| ----------------------- | --------------------------------------------- |
| Node discovery          | Discover authorised nodes                     |
| Service discovery       | Resolve available services                    |
| Workload placement      | Select eligible execution resources           |
| Horizontal scaling      | Add or remove execution nodes                 |
| Vertical scaling        | Adapt to hardware changes                     |
| Load balancing          | Distribute eligible workloads                 |
| Affinity                | Respect workload locality                     |
| Anti-affinity           | Separate correlated failure risks             |
| Leases                  | Time-bounded execution ownership              |
| Fencing                 | Reject stale exclusive owners                 |
| Failover                | Reassign eligible workloads safely            |
| Partition tolerance     | Continue permitted independent operations     |
| Federation              | Preserve independent administrative authority |
| Geographic distribution | Respect locality requirements                 |
| Rolling upgrades        | Maintain compatible operation                 |

### 20\. Distributed consistency

Not every workload requires global strong consistency.

| Workload                     | Consistency requirement                 |
| ---------------------------- | --------------------------------------- |
| Financial posting            | Authoritative transactional consistency |
| Account balances             | Selected committed financial state      |
| Reports                      | Explicit snapshot and freshness         |
| Notifications                | Eventual delivery where permitted       |
| Operational metrics          | Eventual consistency                    |
| Discovery                    | Controlled staleness                    |
| Offline operations           | Authorised local consistency            |
| Exclusive workload ownership | Verified lease and fencing semantics    |

The runtime must not implement its own financial consensus or replication engine.

Consensus and coordination providers must be integrated through explicit contracts.

### 21\. Network partitions and split-brain prevention

When connectivity is interrupted, the runtime shall preserve locally committed operations, prevent conflicting exclusive execution ownership and continue eligible disconnected operations.

Operations requiring unavailable coordination shall be deferred or refused.

Fencing must be enforced by the resource or service accepting the protected operation. Merely generating a fencing token inside the runtime is insufficient.

### 22\. Distributed failover

Safe failover shall follow this sequence:

```text
Detect failure
    ↓
Determine affected ownership
    ↓
Verify reassignment eligibility
    ↓
Establish new authorised ownership
    ↓
Fence stale execution owners
    ↓
Reconcile uncertain outcomes
    ↓
Resume eligible workloads
    ↓
Verify operational readiness
```

Failover must not produce duplicate financial effects.

### PART V — RESILIENCE AND OPERATIONAL CONTINUITY

### 23\. Self-healing infrastructure

Self-healing shall support diagnosis, containment, safe restart, recovery verification and escalation.

It shall not automatically alter financial records or bypass security policies.

### 24\. Progressive degradation

| Operational state    | Behaviour                                 |
| -------------------- | ----------------------------------------- |
| Normal               | All available authorised capabilities     |
| Resource-constrained | Reduced optional concurrency              |
| Degraded             | Essential workloads prioritised           |
| Critical             | Only safely executable critical workloads |
| Protected read-only  | Verified and authorised reads             |
| Suspended            | Execution paused pending recovery         |

Financial correctness and security remain mandatory in every state.

### 25\. Failure containment

Shared execution infrastructure

Organisation A

Operational

Organisation B

Failure contained; recovery underway

Organisation C

Operational

Isolation must extend across workloads, Books, organisations, tenants, services, processes, nodes, clusters and regions.

Shared dependencies and operating-system failures can still create common failure domains. Stronger containment shall use process or deployment boundaries where required.

### 26\. Failure response matrix

| Failure                    | Required response                            |
| -------------------------- | -------------------------------------------- |
| Abrupt power loss          | Recover from durable authoritative state     |
| Internet outage            | Continue supported offline operations        |
| Database failure           | Refuse unsafe writes                         |
| Memory exhaustion          | Restrict workload admission                  |
| CPU overload               | Throttle optional workloads                  |
| Disk exhaustion            | Prevent unsafe persistence                   |
| Service crash              | Isolate and restart safely                   |
| Device failure             | Coordinate restoration                       |
| Node failure               | Safe workload reassignment                   |
| Regional outage            | Activate disaster recovery                   |
| Corrupted data             | Quarantine and invoke integrity verification |
| Failed upgrade             | Safe rollback where supported                |
| Clock discontinuity        | Preserve execution timing semantics          |
| Restart storm              | Apply restart budgets                        |
| Malicious workload         | Reject or isolate                            |
| Uncertain financial commit | Reconcile before retry                       |

### 27\. High availability and disaster recovery

The runtime shall coordinate redundancy, backup, restoration, failover and recovery verification.

Recovery time objectives and recovery point objectives must be deployment-specific and measurable.

No universal zero-downtime or zero-data-loss guarantee shall be claimed without supporting storage, replication and deployment evidence.

### PART VI — SECURITY, PRIVACY AND SOVEREIGNTY

### 28\. Zero-trust execution

Execution request

Authoritative identity context

Tenant and Book validation

RBAC and ABAC decisions

Zero-trust policy evaluation

Entitlement and resource admission

Authorised service execution

Operational evidence

The runtime must enforce authoritative decisions rather than invent its own security policy.

Client-supplied identity, permissions, roles or ownership claims must not be treated as authoritative.

Missing mandatory security dependencies shall cause affected execution to fail closed.

### 29\. Secure startup and secrets

The existing signing-secret implementation shall be strengthened through portable cryptographic randomness, atomic secret creation, restrictive permissions, controlled rotation and explicit error handling.

Concurrent startup must not generate inconsistent signing identities.

The runtime shall use approved cryptographic and secret providers rather than implement cryptography itself.

### 30\. Privacy-preserving execution

The runtime shall minimise execution-context disclosure, protect temporary data, redact diagnostics and restrict remote execution according to authoritative policy.

Telemetry shall be configurable and must not be a mandatory dependency for offline or self-hosted installations.

### 31\. Sovereignty and data locality

Workload placement must respect authorised data-residency, jurisdiction, organisation and deployment boundaries.

Independent deployments shall retain administrative control over their infrastructure.

The runtime shall enforce supplied locality decisions rather than independently determine legal compliance.

### 32\. Software supply-chain assurance

Runtime activation shall verify required compatibility, integrity, provenance and trust evidence.

Release signing, dependency inventories and software bills of materials belong to the build and release infrastructure. Runtime assurance consumes and verifies that evidence.

### PART VII — REAL-TIME, OFFLINE AND EMBEDDED OPERATION

### 33\. Continuous financial processing

Vimbai users shall be able to access supported financial statements and reports at any minute, hour, day, month or year without waiting for a scheduled accounting-period close.

Transaction entered

User or authorised integration

Execution admission

Runtime and security

Financial validation

Application and accounting

Durable commit

Ledger and storage

Committed event

Existing event infrastructure

Parallel affected-view processing

Authoritative financial components

Current financial statements

Verified consistency and freshness

The runtime shall coordinate immediate processing without independently calculating statements.

Period closing, recognition, adjustments and statutory reporting requirements remain owned by accounting components.

### 34\. Report freshness

| State           | Meaning                                     |
| --------------- | ------------------------------------------- |
| Current         | Required committed state included           |
| Locally current | Current for the authoritative local state   |
| Updating        | Relevant processing incomplete              |
| Historical      | Explicit historical snapshot                |
| Incomplete      | Required information unavailable            |
| Unavailable     | Correct result cannot presently be produced |

Stale reports must never be silently represented as current.

### 35\. Offline-first operation

Supported local financial operations must remain available without mandatory internet connectivity.

Offline execution shall respect authoritative credential, entitlement, security and financial ownership policies.

Operations requiring unavailable external information must be explicitly deferred or refused.

### 36\. Embedded runtime

Vimbai shall support direct execution within host applications without necessarily starting an HTTP listener.

```text
Host application
       ↓
Embedded runtime interface
       ↓
Vimbai Runtime
       ↓
Application service contracts
       ↓
Authoritative financial components
```

Embedded execution shall preserve the same financial and security guarantees as network execution.

### 37\. Multiple runtime instances

A single device may host multiple independent runtime instances where storage and platform contracts permit.

Each instance shall have its own validated configuration, authorised storage access, execution context, resource budget and lifecycle.

Process-wide configuration must not cause one instance to inherit another instance's credentials or storage identity.

### PART VIII — PERFORMANCE AND SCALABILITY

### 38\. Universal deployment profiles

Constrained device

Offline, low-power, adaptive execution

Personal workstation

Independent local operation

Organisation server

Concurrent multi-user execution

Institutional cluster

Distributed processing and fault isolation

Global federation

Independent cooperating deployments

Deployment profiles shall be configurable manifests, not fixed assumptions about hardware or business types.

### 39\. Supported deployment targets

| Deployment               | Architectural target |
| ------------------------ | -------------------- |
| Standalone               | Supported            |
| Embedded                 | Supported            |
| Offline                  | Supported            |
| Air-gapped               | Supported            |
| Self-hosted              | Supported            |
| Client-server            | Supported            |
| Peer-to-peer             | Supported            |
| Multi-node cluster       | Supported            |
| Edge computing           | Supported            |
| Private cloud            | Supported            |
| Hybrid cloud             | Supported            |
| Multi-cloud              | Supported            |
| Multi-region             | Supported            |
| Federated                | Supported            |
| Sovereign infrastructure | Supported            |

These are design targets, not current implementation certifications.

### 40\. Performance objectives

The runtime shall measure throughput, startup time, scheduling latency, execution latency, tail latency, memory footprint, CPU utilisation, queue pressure, recovery duration and energy consumption where measurable.

Performance targets must be established against declared hardware, datasets, workload mixes and consistency requirements.

The design shall accommodate billions of transactions across distributed organisations, but such capacity must be demonstrated through scale testing rather than assumed.

### PART IX — OPERATIONAL MANAGEMENT

### 41\. Operational control plane

Authorised administrators shall be able to inspect runtime health, manage service activation, adjust resource budgets, coordinate maintenance and inspect execution status.

Operational control must not provide unrestricted financial-record modification.

### 42\. Observability

| Category            | Required evidence                    |
| ------------------- | ------------------------------------ |
| Execution           | Active and completed workloads       |
| Scheduling          | Queue pressure and delay             |
| Resources           | Capacity and consumption             |
| Concurrency         | Active tasks and contention          |
| Isolation           | Authorised scope-level utilisation   |
| Distribution        | Node and cluster health              |
| Resilience          | Failures and recovery progress       |
| Security            | Enforcement and operational evidence |
| Financial freshness | Authoritative processing progress    |
| Lifecycle           | State transitions                    |

Diagnostics must be privacy-preserving and independently usable offline.

### 43\. Maintenance and upgrades

The runtime shall coordinate safe maintenance, service replacement, rolling upgrades and compatible schema migrations.

```text
Validate proposed change
    ↓
Stop affected admissions
    ↓
Drain affected workloads
    ↓
Coordinate backup and migration
    ↓
Activate compatible components
    ↓
Verify readiness
    ↓
Resume operation
```

Rollback shall only occur when data and schema compatibility permit it.

### 44\. Graceful shutdown

Shutdown must stop new admissions, drain eligible workloads, reconcile uncertain outcomes, coordinate durable persistence, terminate services and release resources.

Shutdown deadlines shall be configurable.

Abrupt termination must remain recoverable through authoritative durability contracts.

### PART X — CONTRACTS AND DOCUMENTATION

### 45\. Machine-readable contracts

```text
runtime/contracts/
├── runtime.schema.json
├── configuration.schema.json
├── service.schema.json
├── capability.schema.json
├── profile.schema.json
├── workload.schema.json
├── execution-outcome.schema.json
├── resource-budget.schema.json
├── lifecycle.schema.json
├── isolation.schema.json
├── health.schema.json
├── node.schema.json
├── federation.schema.json
├── recovery.schema.json
└── shutdown.schema.json
```

Contracts shall specify versions, required fields, validation, compatibility, failure semantics and authoritative ownership.

### 46\. Deployment manifests

```text
runtime/profiles/
├── core.toml
├── full.toml
├── embedded.toml
├── constrained.toml
├── standalone.toml
├── enterprise.toml
├── distributed.toml
├── federated.toml
└── air-gapped.toml
```

Existing `core` and `full` behaviour shall be preserved or explicitly migrated.

### 47\. Documentation architecture

```text
runtime/docs/
├── architecture/
│   ├── overview.md
│   ├── dependency-boundaries.md
│   ├── execution-model.md
│   ├── concurrency-model.md
│   ├── distributed-model.md
│   ├── resilience-model.md
│   └── security-model.md
├── contracts/
├── subsystems/
├── files/
├── deployment/
├── operations/
├── recovery/
├── verification/
└── migration/
```

Every implementation file shall have an associated design contract following the repository's applicable documentation standards.

At minimum, each file contract shall establish:

```text
PURPOSE
STATUS
SCOPE
RESPONSIBILITIES
NON_RESPONSIBILITIES
DEPENDENCIES
PUBLIC_CONTRACT
INPUTS
OUTPUTS
STATE_MODEL
INVARIANTS
CONCURRENCY
RESOURCE_REQUIREMENTS
SECURITY
FAILURE_SEMANTICS
RECOVERY
COMPATIBILITY
IMPLEMENTATION_REQUIREMENTS
VERIFICATION_REQUIREMENTS
FREEZE_CRITERIA
```

The final naming and documentation conventions must be reconciled against the complete applicable repository governance documents.

### PART XI — VERIFICATION AND PRODUCTION ASSURANCE

### 48\. Comprehensive test structure

```text
runtime/tests/
├── conformance/
├── integration/
├── lifecycle/
├── configuration/
├── capabilities/
├── execution/
├── concurrency/
├── parallelism/
├── scheduling/
├── streaming/
├── durable_execution/
├── resource_pressure/
├── performance/
├── isolation/
├── security/
├── offline/
├── embedded/
├── distributed/
│   ├── node_failure.rs
│   ├── partition_recovery.rs
│   ├── split_brain.rs
│   ├── stale_owner.rs
│   ├── workload_reassignment.rs
│   └── federation.rs
├── resilience/
│   ├── cascading_failure.rs
│   ├── circuit_breaker.rs
│   ├── self_healing.rs
│   └── graceful_degradation.rs
├── recovery/
├── disaster_recovery/
├── fault_injection/
├── chaos/
├── property/
├── model_checking/
├── simulation/
├── stress/
├── endurance/
├── portability/
├── compatibility/
├── upgrades/
└── shutdown/
```

Test-only simulation, chaos and model-checking machinery should be feature-gated or placed in test support rather than unnecessarily included in production builds.

### 49\. Benchmark structure

```text
runtime/benches/
├── startup.rs
├── dispatch.rs
├── scheduling.rs
├── concurrency.rs
├── parallelism.rs
├── streaming.rs
├── resource_allocation.rs
├── isolation.rs
├── distributed_execution.rs
├── recovery.rs
├── shutdown.rs
└── latency.rs
```

### 50\. Mandatory acceptance criteria

| Verification                    | Required result                     |
| ------------------------------- | ----------------------------------- |
| Offline startup                 | No mandatory external connection    |
| Invalid configuration           | Explicit rejection                  |
| Concurrent financial operations | Authoritative invariants preserved  |
| Duplicate workload              | No duplicate financial effects      |
| Organisation isolation          | No unauthorised cross-scope access  |
| Low memory                      | Controlled admission                |
| Low storage                     | Unsafe writes refused               |
| Power loss                      | Safe authoritative recovery         |
| Network partition               | Valid execution ownership preserved |
| Split-brain simulation          | Stale exclusive owners rejected     |
| Service crash                   | Contained recovery                  |
| Failed upgrade                  | Safe recovery or rollback           |
| Long-running workload           | Supported resumability              |
| Embedded operation              | Equivalent security guarantees      |
| Distributed failover            | No duplicate financial effects      |
| Graceful shutdown               | Accurate completion outcomes        |
| Dependency verification         | No prohibited cycles                |
| Safety verification             | No unsafe Rust                      |
| Release verification            | No silently skipped mandatory tests |

### PART XII — IMPLEMENTATION AND MIGRATION

### 51\. Existing application migration

The existing executable must remain available.

```text
rust/apps/local-runtime/
├── Cargo.toml
├── src/
│   ├── main.rs
│   ├── cli.rs
│   ├── bootstrap.rs
│   └── composition.rs
└── tests/
    └── offline.rs
```

| File           | Responsibility                           |
| -------------- | ---------------------------------------- |
| main.rs        | Thin executable entry point              |
| cli.rs         | Existing command-line compatibility      |
| bootstrap.rs   | Construct runtime configuration          |
| composition.rs | Inject existing services and handlers    |
| offline.rs     | Preserve and strengthen end-to-end tests |

The API server, worker and synchronisation server shall adopt the shared runtime incrementally.

### 52\. Existing functionality extraction

| Existing mechanism        | Migration requirement                          |
| ------------------------- | ---------------------------------------------- |
| Local Tokio startup       | Extract reusable executor configuration        |
| Sync-server Tokio startup | Adopt shared lifecycle infrastructure          |
| API concurrency limits    | Consolidate generic admission mechanism        |
| API request timeouts      | Integrate execution deadlines                  |
| API idempotency           | Preserve authoritative mechanism               |
| Worker periodic execution | Adopt shared scheduling                        |
| Gateway routing           | Preserve existing manifest authority           |
| Local profiles            | Migrate to validated manifests                 |
| JWT secret initialisation | Secure provider-based initialisation           |
| Storage selection         | Preserve existing database selection authority |
| Event broker              | Integrate lifecycle and supervision            |
| Offline synchronisation   | Integrate scheduling and recovery              |

### 53\. Implementation sequence

* Repository reconciliation — Complete source, dependency, ADR, governance and roadmap inspection.

* Runtime foundation — Create workspace member, contracts, configuration and lifecycle.

* Existing runtime extraction — Preserve current executable behaviour and tests.

* Concurrency and scheduling — Consolidate admission, deadlines, queues and execution ownership.

* Resources and adaptation — Hardware discovery, memory, energy and workload budgets.

* Security and isolation — Authoritative enforcement and independent execution scopes.

* Durable execution and resilience — Recovery, supervision, checkpoints and self-healing.

* Offline and embedded execution — Independent host-controlled runtime instances.

* Streaming and real-time execution — Bounded pipelines and financial freshness coordination.

* Distributed infrastructure — Placement, leases, fencing, failover and federation.

* Availability and disaster recovery — Continuity planning and verified restoration.

* Production verification — Conformance, stress, endurance, security and portability testing.

Advanced capabilities shall be introduced incrementally through verified implementations, not hundreds of empty placeholder files.

### 54\. Design freeze criteria

The runtime design may be considered ready for implementation only when:

* Every proposed subsystem has an unambiguous owner.

* Every implementation file has a complete design contract.

* Existing mechanisms have documented migration paths.

* Dependencies and interfaces have been verified against source.

* Applicable architectural decisions have been reconciled.

* Runtime and financial invariants are explicitly defined.

* Failure and recovery semantics are specified.

* Security boundaries are established.

* Verification criteria are measurable.

* Unresolved architectural conflicts have been addressed.

### PART XIII — FUNDAMENTAL GUARANTEES

### 55\. Runtime guarantees

| Guarantee         | Requirement                                               |
| ----------------- | --------------------------------------------------------- |
| Liveness          | Eligible workloads make progress under stated assumptions |
| Fairness          | Prevent avoidable starvation                              |
| Boundedness       | Controlled resource consumption                           |
| Quiescence        | Safe execution suspension                                 |
| Concurrency       | Independent workloads execute concurrently                |
| Parallelism       | Eligible simultaneous computation                         |
| Elasticity        | Adaptive execution capacity                               |
| Containment       | Restricted failure propagation                            |
| Recoverability    | Safe restoration of execution                             |
| Availability      | Continue unaffected supported operations                  |
| Predictability    | Understandable operational behaviour                      |
| Reproducibility   | Reconstruct supported execution conditions                |
| Observability     | Inspect operational state                                 |
| Controllability   | Authorised operational intervention                       |
| Composability     | Coordinate independent services                           |
| Portability       | Multiple supported platforms                              |
| Interoperability  | Compatible infrastructure integration                     |
| Sovereignty       | Independent deployment                                    |
| Energy efficiency | Resource-sensitive operation                              |
| Privacy           | Minimise information exposure                             |
| Security          | Authorised execution                                      |
| Evolvability      | Long-term architectural development                       |

### 56\. Preservation of ledger guarantees

| Ledger guarantee | Runtime obligation                            |
| ---------------- | --------------------------------------------- |
| Atomicity        | Preserve authoritative transaction boundaries |
| Consistency      | Never bypass financial invariants             |
| Isolation        | Respect financial and organisational scopes   |
| Durability       | Never falsely acknowledge persistence         |
| Immutability     | Never rewrite committed history               |
| Determinism      | Preserve required execution semantics         |
| Idempotency      | Coordinate safe retries                       |
| Traceability     | Correlate execution and financial outcomes    |
| Recoverability   | Reconcile interrupted operations              |

The runtime does not independently provide these ledger guarantees. It preserves and supports the guarantees established by the ledger, application and storage components.

### 57\. Ultimate runtime characteristics

Massively concurrent

Highly parallel

Distributed

Federated

Decentralised

Self-healing

Self-adaptive

Self-protecting

Self-monitoring

Hardware-aware

Energy-aware

Resource-efficient

Fault-tolerant

Disaster-resilient

Highly available

Offline-first

Privacy-preserving

Secure by design

Database-neutral

Cloud-independent

Cross-platform

Deterministic where required

Independently verifiable

Extensible

Sovereign

Long-term maintainable

### 58\. Final repository assessment

| Item                                       | Status            |
| ------------------------------------------ | ----------------- |
| Existing local runtime                     | Verified present  |
| Shared runtime crate                       | Verified absent   |
| Existing API concurrency admission         | Verified present  |
| Existing request idempotency               | Verified present  |
| Existing worker execution                  | Verified present  |
| Existing event broker integration          | Verified present  |
| Existing offline synchronisation           | Verified present  |
| Consolidated runtime architecture          | Specified         |
| Expanded concurrency architecture          | Specified         |
| Distributed architecture                   | Specified         |
| Resilience and self-healing architecture   | Specified         |
| Resource adaptation architecture           | Specified         |
| Full per-file design contracts             | Still required    |
| Complete dependency and ADR reconciliation | Still required    |
| Implementation                             | Not performed     |
| Compilation and testing                    | Not performed     |
| D4 readiness                               | Not yet certified |

### Final architectural direction

`rust/crates/platform/runtime/` shall become Vimbai's universal, resilient, concurrent, parallel, distributed and hardware-adaptive execution infrastructure.

It shall allow Vimbai to evolve from an offline personal financial system into independently deployable global financial infrastructure without replacing or duplicating its authoritative financial engines.

Repository verification limitation: I freshly inspected the repository through the Repository Manager, confirmed the absence of the proposed crate, examined relevant source excerpts and reused the earlier local-runtime inspection at the same commit. However, I have not exhaustively read every dependency, all 66,436 characters of `AGENTS.md`, every applicable ADR, open pull request, branch or CI workflow. Therefore, this is a consolidated architectural design, not a frozen D4 specification. No repository files have been modified.


## TRUST design upgrade: implementation handoff

Preserve existing owners, compatibility obligations and published interfaces. Treat the evidence packet as additional design and test requirements; do not enable behavior from documentation alone.

See [repository adoption and verification](../../../../review/BATCH-118-REPOSITORY-ADOPTION.md). The existing design above is retained verbatim. These additions are proposed requirements, not runtime evidence or blanket supersession.

**Batch 087 implementation handoff reconciliation.** Order writer fencing and original-ID resolution before fallback or roll-forward. See [operation contracts](../../../../review/BATCH-087-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-087-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 077 implementation handoff reconciliation.** Separate read-only hold, exact compatible binary rollback and qualified roll-forward; always fence stale writers and job replay. See [operation contracts](../../../../review/BATCH-077-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-077-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 076 implementation handoff reconciliation.** Require durable publish/revoke fences for duplicate or interrupted requests; preserve original lookup without widening scope. See [operation contracts](../../../../review/BATCH-076-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-076-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 075 implementation handoff reconciliation.** Use native Safe Rust and durable per-slice version fences to serialize return, acceptance and retries. See [operation contracts](../../../../review/BATCH-075-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-075-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 074 implementation handoff reconciliation.** Require native Safe Rust and durable scoped schedule/bank-allocation fences, with original identity under retry. See [operation contracts](../../../../review/BATCH-074-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-074-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 073 implementation handoff reconciliation.** Require native Safe Rust and durable version fences across eligible receivable/allowance/recovery capacities, with original-id result preservation. See [operation contracts](../../../../review/BATCH-073-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-073-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 072 implementation handoff reconciliation.** Require native Safe Rust and durable scoped row/revision fences across workers rather than read-then-write deduplication assumptions. See [operation contracts](../../../../review/BATCH-072-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-072-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 071 implementation handoff reconciliation.** Native Safe Rust and durable lot fences prevent double issue, holds, and duplicate entitlement from competing workers. See [operation contracts](../../../../review/BATCH-071-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-071-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 070 implementation handoff reconciliation.** Use native Safe Rust and durable scoped allocation fences; prevent races assigning the same source or destination line twice. See [operation contracts](../../../../review/BATCH-070-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-070-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 069 implementation handoff reconciliation.** Use native Safe Rust and durable per-owner version fences; replay can resolve original operation rather than repeating stock movement or cost. See [operation contracts](../../../../review/BATCH-069-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-069-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 068 implementation handoff reconciliation.** Native Safe Rust and durable per-slot version fences; restart, failover and worker redelivery are not new invoicing intents. See [operation contracts](../../../../review/BATCH-068-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-068-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 067 implementation handoff reconciliation.** Use native Safe Rust plus durable caps and compare-and-set for concurrent use or refund, and preserve original outcome on replay. See [operation contracts](../../../../review/BATCH-067-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-067-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 066 implementation handoff reconciliation.** Native Safe Rust and durable scoped version fences prevent double settlement allocation and double consolidation overlays. See [operation contracts](../../../../review/BATCH-066-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-066-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 065 implementation handoff reconciliation.** Native Safe Rust and durable owner-version fences prevent duplicate allocation or restricted-use admission across concurrent consumers. See [operation contracts](../../../../review/BATCH-065-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-065-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 064 implementation handoff reconciliation.** Require native Safe Rust concurrency with durable per-lot version fences; supplier replay or worker ordering alone cannot serialize valuation. See [operation contracts](../../../../review/BATCH-064-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-064-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 063 implementation handoff reconciliation.** Native Safe Rust concurrency and generation fences across workers are required for cutover; projection visibility alone is not authority. See [operation contracts](../../../../review/BATCH-063-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-063-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 061 implementation handoff reconciliation.** Native Safe Rust with backend serialization and version fences; queue ordering is not period admission proof. See [operation contracts](../../../../review/BATCH-061-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-061-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 060 implementation handoff reconciliation.** Use native Safe Rust and authoritative version fences; cached readiness is not consent or server-side admission. See [operation contracts](../../../../review/BATCH-060-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-060-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 059 implementation handoff reconciliation.** Use native Safe Rust concurrency and durable per-component admission fences for disposal changes and replay. See [operation contracts](../../../../review/BATCH-059-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-059-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 058 implementation handoff reconciliation.** Use Safe Rust native concurrency plus durable version fencing for payroll corrections and redelivery. See [operation contracts](../../../../review/BATCH-058-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-058-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 057 implementation handoff reconciliation.** Safe Rust concurrency and durable version checks prevent double consumption; redelivery is not another operation. See [operation contracts](../../../../review/BATCH-057-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-057-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 056 implementation handoff reconciliation.** Use native Safe Rust concurrency and durable version fences; scheduler ordering and in-process mutexes do not establish cross-node exclusivity. See [operation contracts](../../../../review/BATCH-056-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-056-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 111 reconciliation.** Use durable occurrence identity and independent owner receipt for worker claims and ambiguous outcomes. See [depth review](../../../../review/BATCH-111-WORKER-EVENT-SYNC-PACKET.md).


---

## Candidate 112: retained planned design and original historical acceptance catalogue

# Ownership

This file owns portable concurrency, dispatch and resource contract.

# Does not own

This file does not own identity authentication, actor permissions, custody or authoritative posting.

# Invariants

Revision 40 source observation at 2187ba166dcc (blob fc43bc6f119bf4c696d1a52570cd509825a24c14): The dedicated Runtime directory is design-only; worker routes are distributed through compiled neighbors.
Proposed protected behavior: Schedule fair, bounded work; domain owner determines whether effects are legal and proves durable outcomes.


Revision 88. Runtime remains design-only at the pinned source baseline. Stage 1: build task scopes and explicit in-memory admission against an injectable monotonic clock; retain the API’s existing limits and response vocabulary. Stage 2: add versioned durable queue, lease and fenced recovery adapters. Stage 3: migrate only effect handlers that can look up the original scoped operation and verify immutable owner receipts. Stage 4: qualify distributed takeover and protected replay before admitting general traffic.
Proposed admission port: admit(WorkloadSpec, PolicyRevision) -> Reservation | Refusal. WorkloadSpec includes ScopeKey, OperationId, canonical PayloadDigest, requested Guarantee, ResourceClaims, serial keys and deadline. Reserve all required claims or none; expose an opaque move-only lease containing the version and generation. Queue admission does not establish the owner accepted a business effect.
Proposed effect port: resolve(ScopeKey, OperationId, PayloadDigest) -> NotFound | Pending | Committed(ReceiptRef) | Rejected(EvidenceRef) | Unknown. NotFound is sufficient for resubmission only where the owner contract proves the attempt never started or provides atomic same-key deduplication. Persist Issued before network handoff. Record completed cursor with matching owner receipt, not transport acknowledgment.
State transitions: Admitted → Claimed(epoch) → Issued → OutcomeUnknown or Committed/Rejected. Definite pre-effect failure or cancelled unstarted work may terminate before Issued. After Issued, cancellation is a separate signal; rollback requires an independently authorized compensating action. A committed state cannot transition backwards. Epoch validation and owner commit must be atomic for fenced work.
Native concurrency is structured execution and synchronization, not a synonym for parallel workers. On one core, scheduling still permits fair overlapping I/O and cancel/join semantics. Parallel execution is optional for independent ready work; exactly one current writer per serial key and effect scope. Reserve configurable cleanup headroom under exhaustion.
Migration gate: preserve current HTTP timeouts, queue refusals and best-effort real-time sockets. Version protected status/replay separately so legacy success is not silently relabelled as durability. Deploy in shadow mode with no extra writes, compare receipts and classified outcomes, activate by scope, then roll back routing without rewinding accepted outcomes or reusing stale epochs.
Reconciliation rule: All listed cases are historical proposed acceptance evidence only. Runtime remains design-only at exact pin; proposed outcomes cannot serve as observed durable effects, implementation or backend qualification. Keep independently supplied outcome/record metadata separate from actual owner effects and preserve original scope/revision.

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

Versioned scoped identifiers and revisions; encode operation identity, attempt identity and proof type separately. Preserve missing and unknown states without materializing protected payloads in logs.

# Testing

Proposed acceptance (NotRun): A planned task graph carries historical fixture identifiers and a candidate result without independent owner receipt. A catalogue read must retain exact case text and NotRun states, never report implementation or execution success.

Proposed acceptance IDs RQ01, RQ03, RQ05, RQ09 in PROFILE-ACCEPTANCE.md. These cases are NotRun.

Revision 88 acceptance register (proposed; all NotRun). Runtime does not have source at the pinned commit; checks of existing caller behavior are separate.
IC88-01 (NotRun). Given Start two independent scoped tasks with one write key each, then cancel their parent while the second awaits a second resource. Expected: The cancelled parent joins both handles; reservations reconcile to zero; no attempt on the waiting task can issue a new write after stop. A separately admitted sibling scope completes normally.
IC88-02 (NotRun). Given Run a two-node chain, lose the first node response after submitting its owner write, and include a third unrelated node. Expected: Do not dispatch the dependent node while outcome is unknown. The unrelated node may complete. After lookup returns the original matching receipt, dispatch the dependent node once.
IC88-03 (NotRun). Given Configure two active slots and one waiting slot; hold both active jobs and submit two more. Expected: One additional job waits; the next gets a typed capacity refusal without enqueue. When a running slot frees, dispatch the eligible waiting job once.
IC88-04 (NotRun). Given Offer 64 decoded bytes of credit while next segment requires 80, then disconnect and send an old credit message. Expected: No checkpoint movement or read beyond reserved bytes; old-generation credit does not raise the reconnect budget; resume only after fresh credit.
IC88-05 (NotRun). Given Kill worker after owner commits operation O but before worker stores receipt; activate a new worker. Expected: New worker queries O, stores matching owner receipt and records one committed effect. Changed digest for O is a conflict, not a fresh attempt.
IC88-06 (NotRun). Given A 20-byte reservation reaches 15 used bytes, then asks for an additional allocation of 12 from that same claim. Expected: Reject growth before allocating, retain the original 15 bytes until release, and preserve any pending effect recovery identity.
IC88-07 (NotRun). Given Start shutdown while a blocking task has issued an unresolved effect and misses its drain deadline. Expected: Refuse new normal admission, keep the live handle charged until exit, and record the pending identity. Do not report clean shutdown.
IC88-08 (NotRun). Given Partition old epoch 11 holder from coordinator, transfer to epoch 12 and send old delayed write to the owner. Expected: New epoch is eligible after verification; owner rejects epoch 11 without mutating data. Reconnected old worker cannot grant itself authority.
IC88-09 (NotRun). Given Send a real-time message to two sockets; fail appending its observed delivery record. Expected: Retain socket fan-out as legacy behavior; this does not provide a durable consumer receipt. A protected consumer never moves its durable cursor on socket count.
IC88-10 (NotRun). Given Declare a DAG containing A→B→A. Expected: Reject before any dispatch or reservation; return a stable witness independent of map insertion order.
IC88-11 (NotRun). Given Replay the same durable queue request with same operation identity but a different semantic digest. Expected: Reject conflict; no new work or evidence is created and the previous accepted input remains unchanged.
IC88-12 (NotRun). Given Let an API handler time out after submitting a write, while the owner reply is delayed. Expected: Keep legacy HTTP timeout response for compatible clients; protected status is unknown until original-key resolution, not aborted or posted.
IC88-13 (NotRun). Given Disconnect a real-time relay and restart its exclusive queue before recovering a protected subscription. Expected: Legacy events remain opportunistic. Protected subscription resumes from consumer checkpoint; missing segments produce an explicit gap, never synthetic acknowledgments.
IC88-14 (NotRun). Given Put an accelerator that approximates decimal values under a workload requiring exact Money outputs. Expected: Do not select the accelerator. Use only a prequalified exact backend within budget, or refuse with unsupported guarantee.
IC88-15 (NotRun). Given Load a saved checkpoint whose schema/plan digest differs from the activated workload revision. Expected: Quarantine the stale checkpoint and revalidate or follow explicit migration; do not advance a cursor or submit effects from the stale plan.
IC88-16 (NotRun). Given Deliver a cancellation notice twice after effect owner committed but before the worker's first acknowledgment. Expected: The owner receipt still resolves to committed; duplicates create neither a second effect nor a reversal.


---

[Original pinned master retained verbatim above.]
## Rev147: Runtime file-level readiness

[Acceptance and compatibility gates](RUNTIME-ACCEPTANCE-147.md): 519 previously uncovered mapped Rust targets now have colocated designs. These do not change implementation or deployment. Runtime acceptance remains NotRun.

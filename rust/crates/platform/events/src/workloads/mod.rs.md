<!-- Src Workloads module boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns composition of the named workloads module interfaces, including `archival_workload.rs`, `checkpoint_contract.rs`, `federation_workload.rs`, `reconciliation_workload.rs`, `replay_workload.rs`, `runtime_binding.rs`, `streaming_workload.rs`, `workload_descriptor.rs`. The pinned owner design declares `src/workloads/mod.rs` at line 2620.

# Does not own

This file does not own another crate’s authority, runtime effects from module import, or implementation of its child modules.

# Invariants

Bound native concurrency with policy-driven capacity, structured cancellation and scoped fences. Offline writes and replica catch-up stay provisional until authority is requalified. Recovery reconciles original operations without inventing completion or discarding prior evidence. Expose only declared child interfaces: `archival_workload.rs`, `cancellation_contract.rs`, `checkpoint_contract.rs`, `consumer_workload.rs`, `delivery_workload.rs`, `federation_workload.rs`, `publication_workload.rs`, `reconciliation_workload.rs`, `replay_workload.rs`, `resource_requirements.rs`, `runtime_binding.rs`, `streaming_workload.rs`, `workload_descriptor.rs`. Import does not render, publish, transmit or grant access. Expose each previously verified child interface only in its declared role: `archival_workload.rs`, `checkpoint_contract.rs`, `federation_workload.rs`, `reconciliation_workload.rs`, `replay_workload.rs`, `runtime_binding.rs`, `streaming_workload.rs`, `workload_descriptor.rs`. Importing the group dispatches no work.

# Integration

~~~text
original scoped operations and qualified snapshots
   ↓
Src Workloads module boundary
   ↓
recoverable event coordination
~~~

# Scalability

No semantic limit is imposed on eligible workloads module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `StaleFence`, `ResumeBlocked`, `BudgetExceeded`, `OutcomeUnknown`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `OperationId`, `Scope`, `Partition`, `Fence`, `Checkpoint`, `ResourceBudget`, `PayloadRevision`, `Outcome`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. Cancel after durable dispatch intent but before receiving an attempt result. Resume only under the current writer fence and original identity; disallow duplicate sends and report unverifiable delivery as unknown. In a synthetic composition fixture, import each previously qualified child (`archival_workload.rs`, `checkpoint_contract.rs`, `federation_workload.rs`, `reconciliation_workload.rs`, `replay_workload.rs`, `runtime_binding.rs`, `streaming_workload.rs`, `workload_descriptor.rs`) from the owner module and compare its typed scope with the declared evidence. A child missing or from an incompatible scope must not silently reappear via a sibling export. Observe no service calls or owner writes when importing this module.

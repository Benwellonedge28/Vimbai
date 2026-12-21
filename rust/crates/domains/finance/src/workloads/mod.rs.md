<!-- Src Workloads module boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns composition of the named workloads module interfaces, including `appraisal_workload.rs`, `batch_contract.rs`, `cancellation_contract.rs`, `financial_review_workload.rs`, `progress_contract.rs`, `projection_workload.rs`, `resource_requirements.rs`, `scenario_workload.rs`, `streaming_contract.rs`, `workload_descriptor.rs`. The pinned owner design declares `src/workloads/mod.rs` at line 1978.

# Does not own

This file does not own another crate’s authority, runtime effects from module import, or implementation of its child modules.

# Invariants

Scoped original identity governs restore and retry; an older replica cannot replace observed inputs, resume a rejected write, or inherit authorization. Expose only the mapped local interfaces: `appraisal_workload.rs`, `batch_contract.rs`, `cancellation_contract.rs`, `financial_review_workload.rs`, `progress_contract.rs`, `projection_workload.rs`, `resource_requirements.rs`, `scenario_workload.rs`, `streaming_contract.rs`, `workload_descriptor.rs`. Importing the module makes no provider call and records no financial effect. Expose each previously verified child interface only in its declared role: `appraisal_workload.rs`, `batch_contract.rs`, `cancellation_contract.rs`, `financial_review_workload.rs`, `progress_contract.rs`, `projection_workload.rs`, `resource_requirements.rs`, `scenario_workload.rs`, `streaming_contract.rs`, `workload_descriptor.rs`. Importing the group dispatches no work.

# Integration

~~~text
versioned source and durable operation checkpoints
   ↓
Src Workloads module boundary
   ↓
safe replay and migration owners
~~~

# Scalability

No semantic limit is imposed on eligible workloads module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ScopeMismatch`, `CommitUnknown`, `StaleWriter`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `source_id`, `original_operation_id`, `writer_epoch`, `scope_ref`, `resume_cursor`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. Lose acknowledgement after a durable plan revision; resuming by operation ID returns the saved revision without adding a duplicate. In a synthetic composition fixture, import each previously qualified child (`appraisal_workload.rs`, `batch_contract.rs`, `cancellation_contract.rs`, `financial_review_workload.rs`, `progress_contract.rs`, `projection_workload.rs`, `resource_requirements.rs`, `scenario_workload.rs`, `streaming_contract.rs`, `workload_descriptor.rs`) from the owner module and compare its typed scope with the declared evidence. A child missing or from an incompatible scope must not silently reappear via a sibling export. Observe no service calls or owner writes when importing this module.

<!-- Src Workloads module boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns composition of the named workloads module interfaces, including `allocation_workload.rs`, `projection_rebuild_workload.rs`, `reconciliation_workload.rs`, `statement_generation_binding.rs`, `workload_descriptor.rs`. The pinned owner design declares `src/workloads/mod.rs` at line 3061.

# Does not own

This file does not own another crate’s authority, runtime effects from module import, or implementation of its child modules.

# Invariants

Report exact stable scope and evidence; analytical projections and risk signals do not alter amounts due or establish settlement. Incomplete dataset, verified zero and no matching items are distinct. Expose declared child interfaces: `ageing_workload.rs`, `allocation_workload.rs`, `cancellation_contract.rs`, `collection_queue_workload.rs`, `debtor_import_workload.rs`, `impairment_workload.rs`, `partitioning_contract.rs`, `projection_rebuild_workload.rs`, `receipt_import_workload.rs`, `receivable_import_workload.rs`, `reconciliation_workload.rs`, `resource_requirements.rs`, `statement_generation_binding.rs`, `streaming_contract.rs`, `workload_descriptor.rs`. Import is inert and cannot approve or move money. Expose each previously verified child interface only in its declared role: `allocation_workload.rs`, `projection_rebuild_workload.rs`, `reconciliation_workload.rs`, `statement_generation_binding.rs`, `workload_descriptor.rs`. Importing the group dispatches no work.

# Integration

~~~text
qualified balances and snapshot policies
   ↓
Src Workloads module boundary
   ↓
scoped accounting/operational views
~~~

# Scalability

No semantic limit is imposed on eligible workloads module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `IncompleteSnapshot`, `CursorMismatch`, `MetricUnavailable`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `SnapshotId`, `Scope`, `Period`, `Currency`, `MetricEdition`, `Coverage`, `Cursor`, `Status`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. Read 501 eligible items over scoped pages. A partial response cannot claim completeness or show zero outstanding; late movements enter a new snapshot. In a synthetic composition fixture, import each previously qualified child (`allocation_workload.rs`, `projection_rebuild_workload.rs`, `reconciliation_workload.rs`, `statement_generation_binding.rs`, `workload_descriptor.rs`) from the owner module and compare its typed scope with the declared evidence. A child missing or from an incompatible scope must not silently reappear via a sibling export. Observe no service calls or owner writes when importing this module.

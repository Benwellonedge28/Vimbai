<!-- Src Workloads module boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns composition of the named workloads module interfaces, including `bulk_report_workload.rs`, `cancellation_contract.rs`, `checkpoint_binding.rs`, `consolidated_report_workload.rs`, `dashboard_refresh_workload.rs`, `distribution_workload.rs`, `interactive_report_workload.rs`, `partitioning_contract.rs`, `regulatory_report_workload.rs`, `report_rebuild_workload.rs`, `resource_requirements.rs`, `scheduled_report_workload.rs`, `streaming_contract.rs`, `workload_descriptor.rs`. The pinned owner design declares `src/workloads/mod.rs` at line 2767.

# Does not own

This file does not own another crate’s authority, runtime effects from module import, or implementation of its child modules.

# Invariants

Treat events as input, not audit or execution receipt. Deduplicate by owner+event ID and qualify gap-free watermark. Use cooperative cancellation and resolve lost receipts by original operation; restore does not reactivate writer or recipient permission. Expose only declared child interfaces: `bulk_report_workload.rs`, `cancellation_contract.rs`, `checkpoint_binding.rs`, `consolidated_report_workload.rs`, `dashboard_refresh_workload.rs`, `distribution_workload.rs`, `interactive_report_workload.rs`, `partitioning_contract.rs`, `regulatory_report_workload.rs`, `report_rebuild_workload.rs`, `resource_requirements.rs`, `scheduled_report_workload.rs`, `streaming_contract.rs`, `workload_descriptor.rs`. Import does not render, publish, transmit or grant access. Expose each previously verified child interface only in its declared role: `bulk_report_workload.rs`, `cancellation_contract.rs`, `checkpoint_binding.rs`, `consolidated_report_workload.rs`, `dashboard_refresh_workload.rs`, `distribution_workload.rs`, `interactive_report_workload.rs`, `partitioning_contract.rs`, `regulatory_report_workload.rs`, `report_rebuild_workload.rs`, `resource_requirements.rs`, `scheduled_report_workload.rs`, `streaming_contract.rs`, `workload_descriptor.rs`. Importing the group dispatches no work.

# Integration

~~~text
approved source events and immutable snapshots
   ↓
Src Workloads module boundary
   ↓
consistent reporting projection, resume and replay
~~~

# Scalability

No semantic limit is imposed on eligible workloads module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `OutcomeUnknown`, `SourceGap`, `StaleSnapshot`, `AuthorityRevoked`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `OperationId`, `Scope`, `SnapshotId`, `OwnerSequence`, `Fence`, `Watermark`, `Cursor`, `CommitOrDeliveryReceipt`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. Duplicate event 7 updates once. Event 9 before 8 is incomplete, not a committed watermark of 9. An already issued report does not change after repair. In a synthetic composition fixture, import each previously qualified child (`bulk_report_workload.rs`, `cancellation_contract.rs`, `checkpoint_binding.rs`, `consolidated_report_workload.rs`, `dashboard_refresh_workload.rs`, `distribution_workload.rs`, `interactive_report_workload.rs`, `partitioning_contract.rs`, `regulatory_report_workload.rs`, `report_rebuild_workload.rs`, `resource_requirements.rs`, `scheduled_report_workload.rs`, `streaming_contract.rs`, `workload_descriptor.rs`) from the owner module and compare its typed scope with the declared evidence. A child missing or from an incompatible scope must not silently reappear via a sibling export. Observe no service calls or owner writes when importing this module.

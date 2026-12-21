<!-- Src Queries module boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns composition of the named queries module interfaces, including `active_branch_view.rs`, `authorised_projection.rs`, `blocked_process_view.rs`, `book_query.rs`, `compensation_view.rs`, `correlation_query.rs`, `definition_lookup.rs`, `exception_view.rs`, `failed_instance_query.rs`, `instance_lookup.rs`, `organisation_query.rs`, `overdue_task_query.rs`, `pagination_binding.rs`, `participant_task_query.rs`, `pending_task_query.rs`, `process_history_query.rs`, `process_timeline.rs`, `reporting_provider.rs`, `task_lookup.rs`, `workflow_summary.rs`. The pinned owner design declares `src/queries/mod.rs` at line 2408.

# Does not own

This file does not own another crate’s authority, runtime effects from module import, or implementation of its child modules.

# Invariants

Import models as inert data; reject active scripts or unregistered capabilities. Legacy status does not become qualified effect. Simulation and analytical recommendations cannot act; migrate with original IDs and explicit outcome equivalence. Expose mapped local interfaces: `active_branch_view.rs`, `approval_inbox.rs`, `authorised_projection.rs`, `blocked_process_view.rs`, `book_query.rs`, `compensation_view.rs`, `correlation_query.rs`, `definition_lookup.rs`, `exception_view.rs`, `failed_instance_query.rs`, `instance_lookup.rs`, `instance_progress.rs`, `organisation_query.rs`, `overdue_task_query.rs`, `pagination_binding.rs`, `participant_task_query.rs`, `pending_task_query.rs`, `process_history_query.rs`, `process_timeline.rs`, `reporting_provider.rs`, `task_inbox.rs`, `task_lookup.rs`, `workflow_summary.rs`. Importing a module is inert and gives no execution authority. Expose each previously verified child interface only in its declared role: `active_branch_view.rs`, `authorised_projection.rs`, `blocked_process_view.rs`, `book_query.rs`, `compensation_view.rs`, `correlation_query.rs`, `definition_lookup.rs`, `exception_view.rs`, `failed_instance_query.rs`, `instance_lookup.rs`, `organisation_query.rs`, `overdue_task_query.rs`, `pagination_binding.rs`, `participant_task_query.rs`, `pending_task_query.rs`, `process_history_query.rs`, `process_timeline.rs`, `reporting_provider.rs`, `task_lookup.rs`, `workflow_summary.rs`. Importing the group dispatches no work.

# Integration

~~~text
qualified historical records and inert scenario inputs
   ↓
Src Queries module boundary
   ↓
reviewed compatibility/metrics and migration
~~~

# Scalability

No semantic limit is imposed on eligible queries module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `MigrationBlocked`, `UnsupportedModel`, `CoverageMissing`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `Scope`, `DefinitionEdition`, `ImportedRef`, `OriginalId`, `ModelRef`, `RunStatus`, `ObservedCoverage`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. Import a fixture with an unsupported executable operation and validate without running it. Equal completed counts with differing receipts block cutover. In a synthetic composition fixture, import each previously qualified child (`active_branch_view.rs`, `authorised_projection.rs`, `blocked_process_view.rs`, `book_query.rs`, `compensation_view.rs`, `correlation_query.rs`, `definition_lookup.rs`, `exception_view.rs`, `failed_instance_query.rs`, `instance_lookup.rs`, `organisation_query.rs`, `overdue_task_query.rs`, `pagination_binding.rs`, `participant_task_query.rs`, `pending_task_query.rs`, `process_history_query.rs`, `process_timeline.rs`, `reporting_provider.rs`, `task_lookup.rs`, `workflow_summary.rs`) from the owner module and compare its typed scope with the declared evidence. A child missing or from an incompatible scope must not silently reappear via a sibling export. Observe no service calls or owner writes when importing this module.

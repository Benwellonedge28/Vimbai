<!-- Src Resources module boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns composition of the named resources module interfaces, including `backpressure.rs`, `batch_policy.rs`, `budget_line_budget.rs`, `budgeting_resource_profile.rs`, `computation_budget.rs`, `execution_cancellation.rs`, `execution_checkpoint.rs`, `forecast_execution_budget.rs`, `memory_budget.rs`, `optimisation_budget.rs`, `resource_exhaustion.rs`, `scenario_execution_budget.rs`, `simulation_budget.rs`, `storage_budget.rs`, `streaming_policy.rs`. The pinned owner design declares `src/resources/mod.rs` at line 2771.

# Does not own

This file does not own another crate’s authority, runtime effects from module import, or implementation of its child modules.

# Invariants

Atomic amount change and idempotent outcome are required. Provisional offline requests do not spend usable authority; sync ACK is not commit. Resolve unknown outcome by original ID before retry, and use scoped revisions/consistent snapshots. Expose declared child interfaces: `backpressure.rs`, `batch_policy.rs`, `budget_line_budget.rs`, `budgeting_resource_profile.rs`, `computation_budget.rs`, `execution_cancellation.rs`, `execution_checkpoint.rs`, `forecast_execution_budget.rs`, `memory_budget.rs`, `optimisation_budget.rs`, `resource_exhaustion.rs`, `scenario_execution_budget.rs`, `simulation_budget.rs`, `storage_budget.rs`, `streaming_policy.rs`. Importing them does not authorize a mutation. Expose each previously verified child interface only in its declared role: `backpressure.rs`, `batch_policy.rs`, `budget_line_budget.rs`, `budgeting_resource_profile.rs`, `computation_budget.rs`, `execution_cancellation.rs`, `execution_checkpoint.rs`, `forecast_execution_budget.rs`, `memory_budget.rs`, `optimisation_budget.rs`, `resource_exhaustion.rs`, `scenario_execution_budget.rs`, `simulation_budget.rs`, `storage_budget.rs`, `streaming_policy.rs`. Importing the group dispatches no work.

# Integration

~~~text
original scoped operation and qualified owner receipts
   ↓
Src Resources module boundary
   ↓
durable control records and projections
~~~

# Scalability

No semantic limit is imposed on eligible resources module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `OutcomeUnknown`, `RevisionConflict`, `AuthorityRevoked`, `BudgetExceeded`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `OperationId`, `Scope`, `ExpectedRevision`, `OwnerSequence`, `Fence`, `Watermark`, `CommitReceipt`, `Outcome`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. Two concurrent USD 60 reservations against USD 100 cannot both succeed. Commit one then lose its reply; resolving the original ID returns one receipt and does not apply again. In a synthetic composition fixture, import each previously qualified child (`backpressure.rs`, `batch_policy.rs`, `budget_line_budget.rs`, `budgeting_resource_profile.rs`, `computation_budget.rs`, `execution_cancellation.rs`, `execution_checkpoint.rs`, `forecast_execution_budget.rs`, `memory_budget.rs`, `optimisation_budget.rs`, `resource_exhaustion.rs`, `scenario_execution_budget.rs`, `simulation_budget.rs`, `storage_budget.rs`, `streaming_policy.rs`) from the owner module and compare its typed scope with the declared evidence. A child missing or from an incompatible scope must not silently reappear via a sibling export. Observe no service calls or owner writes when importing this module.

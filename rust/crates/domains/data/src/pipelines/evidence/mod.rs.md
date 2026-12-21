<!-- Src Pipelines Evidence module boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns composition of the named evidence module interfaces, including `execution_receipt.rs`, `measurements.rs`, `run_history.rs`, `step_history.rs`. The pinned owner design declares `src/pipelines/evidence/mod.rs` at line 378.

# Does not own

This file does not own another crate’s authority, runtime effects from module import, or implementation of its child modules.

# Invariants

Do not normalize missing or rejected amounts to zero. Query NotRun, executed with no rows and verified numeric zero are different, with exact row-level accounting. Expose the mapped local interfaces: `execution_receipt.rs`, `measurements.rs`, `run_history.rs`, `step_history.rs`. Loading a module does not activate permissions or change durable state. Expose each previously verified child interface only in its declared role: `execution_receipt.rs`, `measurements.rs`, `run_history.rs`, `step_history.rs`. Importing the group dispatches no work.

# Integration

~~~text
authorized source batch and approved transformation edition
   ↓
Src Pipelines Evidence module boundary
   ↓
qualified warehouse query and reviewed consumers
~~~

# Scalability

No semantic limit is imposed on eligible pipelines / evidence module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `IncompleteCoverage`, `TransformUnqualified`, `QueryNotExecuted`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `source_batch_id`, `row_id`, `transform_edition`, `quality_kind`, `query_execution_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. A legacy empty response without query execution evidence is not a verified zero total; approved query with an empty result reports no rows explicitly. In a synthetic composition fixture, import each previously qualified child (`execution_receipt.rs`, `measurements.rs`, `run_history.rs`, `step_history.rs`) from the owner module and compare its typed scope with the declared evidence. A child missing or from an incompatible scope must not silently reappear via a sibling export. Observe no service calls or owner writes when importing this module.

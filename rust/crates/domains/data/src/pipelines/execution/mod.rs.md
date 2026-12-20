<!-- Src Pipelines Execution interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `attempt.rs`, `cancellation.rs`, `completion.rs`, `dispatch.rs`, `resume.rs`, `retry_policy.rs`, `run.rs`, `state.rs`. The pinned owner design declares `src/pipelines/execution/mod.rs` at line 367.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Do not normalize missing or rejected amounts to zero. Query NotRun, executed with no rows and verified numeric zero are different, with exact row-level accounting. Expose the mapped local interfaces: `attempt.rs`, `cancellation.rs`, `checkpoint.rs`, `completion.rs`, `dispatch.rs`, `resume.rs`, `retry_policy.rs`, `run.rs`, `state.rs`. Loading a module does not activate permissions or change durable state. Verify the declared composition of these previously qualified child contracts: `attempt.rs`, `cancellation.rs`, `completion.rs`, `dispatch.rs`, `resume.rs`, `retry_policy.rs`, `run.rs`, `state.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
authorized source batch and approved transformation edition
   ↓
Src Pipelines Execution interface composition
   ↓
qualified warehouse query and reviewed consumers
~~~

# Scalability

No semantic limit is imposed on eligible pipelines / execution module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `IncompleteCoverage`, `TransformUnqualified`, `QueryNotExecuted`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `source_batch_id`, `row_id`, `transform_edition`, `quality_kind`, `query_execution_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. A legacy empty response without query execution evidence is not a verified zero total; approved query with an empty result reports no rows explicitly. For this module, compare closure over `attempt.rs`, `cancellation.rs`, `completion.rs`, `dispatch.rs`, `resume.rs`, `retry_policy.rs`, `run.rs`, `state.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.

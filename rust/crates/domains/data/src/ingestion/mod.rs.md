<!-- Src Ingestion interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `checkpoint.rs`, `deduplication.rs`, `publication.rs`, `quarantine.rs`, `reconciliation.rs`, `request.rs`, `session.rs`, `staging.rs`, `validation.rs`. The pinned owner design declares `src/ingestion/mod.rs` at line 293.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Do not normalize missing or rejected amounts to zero. Query NotRun, executed with no rows and verified numeric zero are different, with exact row-level accounting. Expose the mapped local interfaces: `batch/`, `change_capture/`, `checkpoint.rs`, `deduplication.rs`, `publication.rs`, `quarantine.rs`, `reconciliation.rs`, `request.rs`, `session.rs`, `staging.rs`, `streaming/`, `validation.rs`. Loading a module does not activate permissions or change durable state. Verify the declared composition of these previously qualified child contracts: `checkpoint.rs`, `deduplication.rs`, `publication.rs`, `quarantine.rs`, `reconciliation.rs`, `request.rs`, `session.rs`, `staging.rs`, `validation.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
authorized source batch and approved transformation edition
   ↓
Src Ingestion interface composition
   ↓
qualified warehouse query and reviewed consumers
~~~

# Scalability

No semantic limit is imposed on eligible ingestion module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `IncompleteCoverage`, `TransformUnqualified`, `QueryNotExecuted`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `source_batch_id`, `row_id`, `transform_edition`, `quality_kind`, `query_execution_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. A legacy empty response without query execution evidence is not a verified zero total; approved query with an empty result reports no rows explicitly. For this module, compare closure over `checkpoint.rs`, `deduplication.rs`, `publication.rs`, `quarantine.rs`, `reconciliation.rs`, `request.rs`, `session.rs`, `staging.rs`, `validation.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.

<!-- Data gap detection contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the gap detection contract for Data `ingestion/change_capture`. The planned target `src/ingestion/change_capture/gap_detection.rs` appears in the pinned master at source line 324.

# Does not own

This file does not own domain source mutations, Accounting outcomes, access rights, legal determinations or writer activation; no external dispatch, physical control, or financial effect.

# Invariants

Do not normalize missing or rejected amounts to zero. Query NotRun, executed with no rows and verified numeric zero are different, with exact row-level accounting. For gap detection, carry ingestion / change capture data with immutable identity, effective scope and version. Evidence from each owner advances only its own outcome.

# Integration

~~~text
authorized source batch and approved transformation edition
   ↓
Data gap detection contract
   ↓
qualified warehouse query and reviewed consumers
~~~

# Scalability

No semantic limit is imposed on eligible gap detection work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `IncompleteCoverage`, `TransformUnqualified`, `QueryNotExecuted`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `source_batch_id`, `row_id`, `transform_edition`, `quality_kind`, `query_execution_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** A legacy empty response without query execution evidence is not a verified zero total; approved query with an empty result reports no rows explicitly. Verify the gap detection result tracks its own scoped evidence; an unavailable owner result stays unresolved.

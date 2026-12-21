<!-- Data checkpoint contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the checkpoint contract for Data `ingestion/streaming`. The planned target `src/ingestion/streaming/checkpoint.rs` appears in the pinned master at source line 316.

# Does not own

This file does not own domain source mutations, Accounting outcomes, access rights, legal determinations or writer activation; no external dispatch, physical control, or financial effect.

# Invariants

Do not normalize missing or rejected amounts to zero. Query NotRun, executed with no rows and verified numeric zero are different, with exact row-level accounting. Continue only the verified scoped range and original operation. A checkpoint may attest durable progress but never grants authority or proves an unrelated financial effect.

# Integration

~~~text
authorized source batch and approved transformation edition
   ↓
Data checkpoint contract
   ↓
qualified warehouse query and reviewed consumers
~~~

# Scalability

No semantic limit is imposed on eligible checkpoint work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `IncompleteCoverage`, `TransformUnqualified`, `QueryNotExecuted`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `source_batch_id`, `row_id`, `transform_edition`, `quality_kind`, `query_execution_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** A legacy empty response without query execution evidence is not a verified zero total; approved query with an empty result reports no rows explicitly. Verify the checkpoint result tracks its own scoped evidence; an unavailable owner result stays unresolved.

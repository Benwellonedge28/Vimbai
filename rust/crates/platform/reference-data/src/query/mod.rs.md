<!-- Src Query interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `batch_query.rs`, `filters.rs`, `historical_query.rs`, `pagination.rs`, `projection.rs`, `request.rs`, `result.rs`, `scope_filter.rs`, `sorting.rs`, `streaming_query.rs`, `temporal_query.rs`. The pinned owner design declares `src/query/mod.rs` at line 1813.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Distinguish effective time from observation time. Corrections create successor revisions and preserve as-reported history; ambiguous or absent knowledge cannot return defaults. Expose the mapped local interfaces: `batch_query.rs`, `filters.rs`, `historical_query.rs`, `pagination.rs`, `projection.rs`, `request.rs`, `result.rs`, `scope_filter.rs`, `sorting.rs`, `streaming_query.rs`, `temporal_query.rs`. Importing the module performs no cache population, authoritative write or reference activation. Verify the declared composition of these previously qualified child contracts: `batch_query.rs`, `filters.rs`, `historical_query.rs`, `pagination.rs`, `projection.rs`, `request.rs`, `result.rs`, `scope_filter.rs`, `sorting.rs`, `streaming_query.rs`, `temporal_query.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
qualified activated editions and business-time queries
   ↓
Src Query interface composition
   ↓
reproducible lookup consumers
~~~

# Scalability

No semantic limit is imposed on eligible query module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `CutoffUnknown`, `EffectiveIntervalConflict`, `UnresolvedRecord`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `record_id`, `valid_from`, `recorded_at`, `as_of`, `edition`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. Correction ingested April 5 applies from March 1. An as-reported March 31 snapshot stays unchanged; the April view resolves the correction explicitly. For this module, compare closure over `batch_query.rs`, `filters.rs`, `historical_query.rs`, `pagination.rs`, `projection.rs`, `request.rs`, `result.rs`, `scope_filter.rs`, `sorting.rs`, `streaming_query.rs`, `temporal_query.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.

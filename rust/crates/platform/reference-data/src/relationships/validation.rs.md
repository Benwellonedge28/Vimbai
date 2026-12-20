<!-- Reference-Data validation; planned design only, no implementation claimed. -->

# Ownership

This file owns the validation contract for Reference Data `relationships`. The planned target `src/relationships/validation.rs` appears in the pinned master at source line 1242.

# Does not own

This file does not own Common numerical or calendar semantics, statutory legal interpretations, accounting standards decisions, market observations, Book permissions or cache storage; no action dispatch, authority change, live mutation or financial effect.

# Invariants

Distinguish effective time from observation time. Corrections create successor revisions and preserve as-reported history; ambiguous or absent knowledge cannot return defaults. For validation, preserve raw source reference and declared units or code namespace. Distinguish unknown, ambiguous, unsupported and confirmed unmapped instead of choosing a default.

# Integration

~~~text
qualified activated editions and business-time queries
   ↓
Reference-Data validation
   ↓
reproducible lookup consumers
~~~

# Scalability

No semantic limit is imposed on eligible validation work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `CutoffUnknown`, `EffectiveIntervalConflict`, `UnresolvedRecord`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `record_id`, `valid_from`, `recorded_at`, `as_of`, `edition`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** Correction ingested April 5 applies from March 1. An as-reported March 31 snapshot stays unchanged; the April view resolves the correction explicitly. Separately verify this validation read model reports unavailable rather than making an unqualified owner result appear complete.

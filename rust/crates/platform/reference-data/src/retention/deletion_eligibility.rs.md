<!-- Retention / deletion eligibility; planned design only, no implementation claimed. -->

# Ownership

This file owns the deletion eligibility contract for Reference Data `retention`. The planned target `src/retention/deletion_eligibility.rs` appears in the [pinned master](../../REFERENCE-DATA-DESIGN.md) at source line 1846.

# Does not own

This file does not own Common numerical or calendar semantics, statutory legal interpretations, accounting standards decisions, market observations, Book permissions or cache storage. No protected action is initiated here.

# Invariants

Distinguish effective time from observation time. Corrections create successor revisions and preserve as-reported history; ambiguous or absent knowledge cannot return defaults. For deletion eligibility, link the retention record to its original source edition, scope and cutoff. Incomplete evidence may not become a qualified read or published edition. Staged data is not active evidence. Aliases do not replace owner identity or authoritative semantics.

# Integration

~~~text
qualified activated editions and business-time queries
   ↓
Retention / deletion eligibility
   ↓
reproducible lookup consumers
~~~

# Scalability

No semantic limit is imposed on eligible deletion eligibility work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `CutoffUnknown`, `EffectiveIntervalConflict`, `UnresolvedRecord`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `record_id`, `valid_from`, `recorded_at`, `as_of`, `edition`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** Use positive and violating scoped fixtures for this rule: For deletion eligibility, link the retention record to its original source edition, scope and cutoff. Replay in the same scope using one incompatible source edition and verify the original qualified result is retained.

<!-- Historical requirements scoped evidence; planned design only, no implementation claimed. -->

# Ownership

This file owns the historical requirements contract for Reference Data `retention`. The pinned owner design declares `src/retention/historical_requirements.rs` at line 1841.

# Does not own

This file does not own provider actions, financial effects, delivery claims, or application mutations.

# Invariants

Distinguish effective time from observation time. Corrections create successor revisions and preserve as-reported history; ambiguous or absent knowledge cannot return defaults. For historical requirements, link the retention record to its original source edition, scope and cutoff. Incomplete evidence may not become a qualified read or published edition.

# Integration

~~~text
qualified activated editions and business-time queries
   ↓
Historical requirements scoped evidence
   ↓
reproducible lookup consumers
~~~

# Scalability

No semantic limit is imposed on eligible historical requirements work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `CutoffUnknown`, `EffectiveIntervalConflict`, `UnresolvedRecord`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `record_id`, `valid_from`, `recorded_at`, `as_of`, `edition`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** Qualified R2 does not erase or supply revised data for historical R1.

<!-- Resolution / conflict resolution; planned design only, no implementation claimed. -->

# Ownership

This file owns the conflict resolution contract for Reference Data `resolution`. The planned target `src/resolution/conflict_resolution.rs` appears in the [pinned master](../../REFERENCE-DATA-DESIGN.md) at source line 1178.

# Does not own

This file does not own Common numerical or calendar semantics, statutory legal interpretations, accounting standards decisions, market observations, Book permissions or cache storage. No protected action is initiated here.

# Invariants

Distinguish effective time from observation time. Corrections create successor revisions and preserve as-reported history; ambiguous or absent knowledge cannot return defaults. For conflict resolution, link the resolution record to its original source edition, scope and cutoff. Incomplete evidence may not become a qualified read or published edition. Staged data is not active evidence. Aliases do not replace owner identity or authoritative semantics.

# Integration

~~~text
qualified activated editions and business-time queries
   ↓
Resolution / conflict resolution
   ↓
reproducible lookup consumers
~~~

# Scalability

No semantic limit is imposed on eligible conflict resolution work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `CutoffUnknown`, `EffectiveIntervalConflict`, `UnresolvedRecord`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `record_id`, `valid_from`, `recorded_at`, `as_of`, `edition`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** Use positive and violating scoped fixtures for this rule: For conflict resolution, link the resolution record to its original source edition, scope and cutoff. Replace one previously qualifying dependency with an unknown result in an otherwise identical replay; do not report readiness or allowance.

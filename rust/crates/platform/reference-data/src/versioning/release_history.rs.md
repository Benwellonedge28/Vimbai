<!-- Versioning / release history; planned design only, no implementation claimed. -->

# Ownership

This file owns the release history contract for Reference Data `versioning`. The planned target `src/versioning/release_history.rs` appears in the [pinned master](../../REFERENCE-DATA-DESIGN.md) at source line 1048.

# Does not own

This file does not own Common numerical or calendar semantics, statutory legal interpretations, accounting standards decisions, market observations, Book permissions or cache storage. No protected action is initiated here.

# Invariants

Distinguish effective time from observation time. Corrections create successor revisions and preserve as-reported history; ambiguous or absent knowledge cannot return defaults. For release history, carry edition or generation, the effective and observed cutoffs and the applicable policy. A late or expired value cannot silently replace the eligible revision. Staged data is not active evidence. Aliases do not replace owner identity or authoritative semantics.

# Integration

~~~text
qualified activated editions and business-time queries
   ↓
Versioning / release history
   ↓
reproducible lookup consumers
~~~

# Scalability

No semantic limit is imposed on eligible release history work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `CutoffUnknown`, `EffectiveIntervalConflict`, `UnresolvedRecord`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `record_id`, `valid_from`, `recorded_at`, `as_of`, `edition`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** Use positive and violating scoped fixtures for this rule: For release history, carry edition or generation, the effective and observed cutoffs and the applicable policy. Lose the reply after the first recorded observation and retry only with its original ID; the result must not represent a new owner operation.

<!-- Query / temporal query; planned design only, no implementation claimed. -->

# Ownership

This file owns the temporal query contract for Reference Data `query`. The planned target `src/query/temporal_query.rs` appears in the [pinned master](../../REFERENCE-DATA-DESIGN.md) at source line 1819.

# Does not own

This file does not own Common numerical or calendar semantics, statutory legal interpretations, accounting standards decisions, market observations, Book permissions or cache storage. No protected effect is executed here.

# Invariants

Distinguish effective time from observation time. Corrections create successor revisions and preserve as-reported history; ambiguous or absent knowledge cannot return defaults. For temporal query, carry edition or generation, the effective and observed cutoffs and the applicable policy. A late or expired value cannot silently replace the eligible revision. A staged or aliased record is not an active owner edition; preserve scope, provenance and effective interval.

# Integration

~~~text
qualified activated editions and business-time queries
   ↓
Query / temporal query
   ↓
reproducible lookup consumers
~~~

# Scalability

No semantic limit is imposed on eligible temporal query work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `CutoffUnknown`, `EffectiveIntervalConflict`, `UnresolvedRecord`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `record_id`, `valid_from`, `recorded_at`, `as_of`, `edition`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** At src/query/temporal_query.rs, use an isolated fixture for this contract: For temporal query, carry edition or generation, the effective and observed cutoffs and the applicable policy. Feed a contrasting observation with identical presentation but conflicting provenance; verify the original scope and no protected effect.

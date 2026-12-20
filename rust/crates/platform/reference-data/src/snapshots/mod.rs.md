<!-- Src Snapshots module boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns composition of the named snapshots module interfaces, including `comparison.rs`, `consistency.rs`, `creation.rs`, `dataset_binding.rs`, `dependency_binding.rs`, `pinning.rs`, `release.rs`, `snapshot.rs`, `snapshot_id.rs`, `snapshot_manifest.rs`, `verification.rs`. The pinned owner design declares `src/snapshots/mod.rs` at line 1123.

# Does not own

This file does not own another crate’s authority, runtime effects from module import, or implementation of its child modules.

# Invariants

Distinguish effective time from observation time. Corrections create successor revisions and preserve as-reported history; ambiguous or absent knowledge cannot return defaults. Expose the mapped local interfaces: `comparison.rs`, `consistency.rs`, `creation.rs`, `dataset_binding.rs`, `dependency_binding.rs`, `pinning.rs`, `release.rs`, `snapshot.rs`, `snapshot_id.rs`, `snapshot_manifest.rs`, `verification.rs`. Importing the module performs no cache population, authoritative write or reference activation. Expose each previously verified child interface only in its declared role: `comparison.rs`, `consistency.rs`, `creation.rs`, `dataset_binding.rs`, `dependency_binding.rs`, `pinning.rs`, `release.rs`, `snapshot.rs`, `snapshot_id.rs`, `snapshot_manifest.rs`, `verification.rs`. Importing the group dispatches no work.

# Integration

~~~text
qualified activated editions and business-time queries
   ↓
Src Snapshots module boundary
   ↓
reproducible lookup consumers
~~~

# Scalability

No semantic limit is imposed on eligible snapshots module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `CutoffUnknown`, `EffectiveIntervalConflict`, `UnresolvedRecord`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `record_id`, `valid_from`, `recorded_at`, `as_of`, `edition`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. Correction ingested April 5 applies from March 1. An as-reported March 31 snapshot stays unchanged; the April view resolves the correction explicitly. In a synthetic composition fixture, import each previously qualified child (`comparison.rs`, `consistency.rs`, `creation.rs`, `dataset_binding.rs`, `dependency_binding.rs`, `pinning.rs`, `release.rs`, `snapshot.rs`, `snapshot_id.rs`, `snapshot_manifest.rs`, `verification.rs`) from the owner module and compare its typed scope with the declared evidence. A child missing or from an incompatible scope must not silently reappear via a sibling export. Observe no service calls or owner writes when importing this module.

<!-- Src Temporal composition boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns the src temporal module surface and declared child composition, including `acquisition_time.rs`, `activation_time.rs`, `effective_period.rs`, `expiry.rs`, `future_effective.rs`, `interval_validation.rs`, `knowledge_period.rs`, `publication_time.rs`, `retrospective_change.rs`. The pinned owner design declares `src/temporal/mod.rs` at line 1056.

# Does not own

This file does not own reinterpreting child records, system-wide authority, or external effects on import.

# Invariants

Distinguish effective time from observation time. Corrections create successor revisions and preserve as-reported history; ambiguous or absent knowledge cannot return defaults. Expose the mapped local interfaces: `acquisition_time.rs`, `activation_time.rs`, `bitemporal/`, `effective_period.rs`, `expiry.rs`, `future_effective.rs`, `interval_validation.rs`, `knowledge_period.rs`, `publication_time.rs`, `retrospective_change.rs`. Importing the module performs no cache population, authoritative write or reference activation. Keep the previously verified interfaces `acquisition_time.rs`, `activation_time.rs`, `effective_period.rs`, `expiry.rs`, `future_effective.rs`, `interval_validation.rs`, `knowledge_period.rs`, `publication_time.rs`, `retrospective_change.rs` in their declared ownership scopes. Composition does not itself apply a business effect.

# Integration

~~~text
qualified activated editions and business-time queries
   ↓
Src Temporal composition boundary
   ↓
reproducible lookup consumers
~~~

# Scalability

No semantic limit is imposed on eligible temporal module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `CutoffUnknown`, `EffectiveIntervalConflict`, `UnresolvedRecord`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `record_id`, `valid_from`, `recorded_at`, `as_of`, `edition`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. Correction ingested April 5 applies from March 1. An as-reported March 31 snapshot stays unchanged; the April view resolves the correction explicitly. Exercise the composition with the verified neighboring interfaces `acquisition_time.rs`, `activation_time.rs`, `effective_period.rs`, `expiry.rs`, `future_effective.rs`, `interval_validation.rs`, `knowledge_period.rs`, `publication_time.rs`, `retrospective_change.rs`. Omit one required child from the synthetic manifest to verify explicit incomplete composition; the remaining children must preserve their own contracts and no external effect occurs.

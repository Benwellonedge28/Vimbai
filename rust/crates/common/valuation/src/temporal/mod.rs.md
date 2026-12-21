<!-- Src Temporal composition boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns the src temporal module surface and declared child composition, including `calculation_date.rs`, `effective_date.rs`, `forecast_horizon.rs`, `knowledge_date.rs`, `temporal_consistency.rs`, `validity_interval.rs`. The pinned owner design declares `src/temporal/mod.rs` at line 1055.

# Does not own

This file does not own reinterpreting child records, system-wide authority, or external effects on import.

# Invariants

Offline or replayed valuation is recalculated only under a new explicit basis; preserve exact decimal output and historical provenance, with no authority restored from cache. Expose only the mapped local interfaces: `calculation_date.rs`, `effective_date.rs`, `forecast_horizon.rs`, `historical_context.rs`, `knowledge_date.rs`, `temporal_consistency.rs`, `validity_interval.rs`. Importing the module makes no provider call and records no financial effect. Keep the previously verified interfaces `calculation_date.rs`, `effective_date.rs`, `forecast_horizon.rs`, `knowledge_date.rs`, `temporal_consistency.rs`, `validity_interval.rs` in their declared ownership scopes. Composition does not itself apply a business effect.

# Integration

~~~text
frozen historical request, edition history and original computation IDs
   ↓
Src Temporal composition boundary
   ↓
read-only replay and review
~~~

# Scalability

No semantic limit is imposed on eligible temporal module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ReplayBasisMismatch`, `EditionUnavailable`, `ScopeDenied`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `as_of`, `evidence_revision`, `operation_id`, `time_basis`, `cursor`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. A corrected observation arrives after the cutoff; reproducing the previous result uses the frozen old edition, while revaluation creates a new linked result. Exercise the composition with the verified neighboring interfaces `calculation_date.rs`, `effective_date.rs`, `forecast_horizon.rs`, `knowledge_date.rs`, `temporal_consistency.rs`, `validity_interval.rs`. Omit one required child from the synthetic manifest to verify explicit incomplete composition; the remaining children must preserve their own contracts and no external effect occurs.

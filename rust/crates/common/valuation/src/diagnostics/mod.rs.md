<!-- Src Diagnostics interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `conflicting_assumptions.rs`, `convergence_failure.rs`, `diagnostic.rs`, `incomplete_valuation.rs`, `invalid_model_parameters.rs`, `missing_inputs.rs`, `numerical_instability.rs`, `stale_market_data.rs`, `unsupported_measurement.rs`, `valuation_disagreement.rs`. The pinned owner design declares `src/diagnostics/mod.rs` at line 1206.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Offline or replayed valuation is recalculated only under a new explicit basis; preserve exact decimal output and historical provenance, with no authority restored from cache. Expose only the mapped local interfaces: `conflicting_assumptions.rs`, `convergence_failure.rs`, `diagnostic.rs`, `incomplete_valuation.rs`, `invalid_model_parameters.rs`, `missing_inputs.rs`, `numerical_instability.rs`, `stale_market_data.rs`, `unsupported_measurement.rs`, `valuation_disagreement.rs`. Importing the module makes no provider call and records no financial effect. Verify the declared composition of these previously qualified child contracts: `conflicting_assumptions.rs`, `convergence_failure.rs`, `diagnostic.rs`, `incomplete_valuation.rs`, `invalid_model_parameters.rs`, `missing_inputs.rs`, `numerical_instability.rs`, `stale_market_data.rs`, `unsupported_measurement.rs`, `valuation_disagreement.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
frozen historical request, edition history and original computation IDs
   ↓
Src Diagnostics interface composition
   ↓
read-only replay and review
~~~

# Scalability

No semantic limit is imposed on eligible diagnostics module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ReplayBasisMismatch`, `EditionUnavailable`, `ScopeDenied`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `as_of`, `evidence_revision`, `operation_id`, `time_basis`, `cursor`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. A corrected observation arrives after the cutoff; reproducing the previous result uses the frozen old edition, while revaluation creates a new linked result. For this module, compare closure over `conflicting_assumptions.rs`, `convergence_failure.rs`, `diagnostic.rs`, `incomplete_valuation.rs`, `invalid_model_parameters.rs`, `missing_inputs.rs`, `numerical_instability.rs`, `stale_market_data.rs`, `unsupported_measurement.rs`, `valuation_disagreement.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.

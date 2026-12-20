<!-- Src Identity interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `calculation_reference.rs`, `dataset_reference.rs`, `experiment_reference.rs`, `model_revision_id.rs`, `observation_reference.rs`, `statistical_method_id.rs`, `statistical_model_id.rs`. The pinned owner design declares `src/identity/mod.rs` at line 429.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Expose the declared local contracts (`calculation_reference`, `dataset_reference`, `experiment_reference`, `model_revision_id`, `observation_reference`, `statistical_method_id`, `statistical_model_id`) without performing a calculation or treating partially covered data as a qualified result. Attach units, purpose, scope, method and data edition. Never convert statistically incomplete coverage into a factual result. Verify the declared composition of these previously qualified child contracts: `calculation_reference.rs`, `dataset_reference.rs`, `experiment_reference.rs`, `model_revision_id.rs`, `observation_reference.rs`, `statistical_method_id.rs`, `statistical_model_id.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
Qualified source references
   ↓
Src Identity interface composition
   ↓
Stable statistical identities
~~~

# Scalability

No semantic limit is imposed on legitimate identity data. Respect execution budgets with bounded memory and explicit continuation, approximation or unavailability.

# Determinism

Pin dataset, method, precision and applicable seed. Order by authorized dataset, effective cutoff and stable scoped observation key. Record any inherently approximate parallel/backend conformance bounds.

# Resource safety

Use safe Rust. Use bounded views and safe numeric/range checks; keep raw confidential data out of diagnostics.

# Errors

Use typed WrongScope / InvalidDomain / MissingObservation / PrecisionLoss outcomes and retain qualified prior state. Individual statistical components must not fabricate numeric defaults for unsupported results.

# Serialization

Version boundary fields `namespace`, `scoped_id`, `revision`, `provenance`. Keep exact and bounded approximate results, units, effective scope and precision distinct. Missing is not zero or a successful result.

# Testing

**Proposed; NotRun.** Typed samples, observations and provenance (NotRun). Use approved synthetic series [1, Missing, 3, 5] with explicit exclusion of missing and common unit U. Count three eligible, one missing and preserve stable observation IDs. Do not treat missing as zero, and do not silently mix records in a different unit or restricted Book. A trained transform must retain its exact training split and be independently replayable. For this module, compare closure over `calculation_reference.rs`, `dataset_reference.rs`, `experiment_reference.rs`, `model_revision_id.rs`, `observation_reference.rs`, `statistical_method_id.rs`, `statistical_model_id.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.

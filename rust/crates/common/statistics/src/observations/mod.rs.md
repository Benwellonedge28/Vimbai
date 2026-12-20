<!-- Src Observations module boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns composition of the named observations module interfaces, including `censored_observation.rs`, `measurement_reference.rs`, `missing_observation.rs`, `observation.rs`, `observation_interval.rs`, `observation_metadata.rs`, `observation_quality.rs`, `observation_status.rs`, `observation_validation.rs`, `observation_value.rs`, `observation_weight.rs`, `truncated_observation.rs`. The pinned owner design declares `src/observations/mod.rs` at line 460.

# Does not own

This file does not own another crate’s authority, runtime effects from module import, or implementation of its child modules.

# Invariants

Expose the declared local contracts (`censored_observation`, `measurement_reference`, `missing_observation`, `observation`, `observation_interval`, `observation_metadata`, `observation_quality`, `observation_status`, `observation_validation`, `observation_value`, `observation_weight`, `truncated_observation`) without performing a calculation or treating partially covered data as a qualified result. Attach units, purpose, scope, method and data edition. Never convert statistically incomplete coverage into a factual result. Expose each previously verified child interface only in its declared role: `censored_observation.rs`, `measurement_reference.rs`, `missing_observation.rs`, `observation.rs`, `observation_interval.rs`, `observation_metadata.rs`, `observation_quality.rs`, `observation_status.rs`, `observation_validation.rs`, `observation_value.rs`, `observation_weight.rs`, `truncated_observation.rs`. Importing the group dispatches no work.

# Integration

~~~text
Authorized source observations
   ↓
Src Observations module boundary
   ↓
Typed sample datapoints
~~~

# Scalability

No semantic limit is imposed on legitimate observations data. Respect execution budgets with bounded memory and explicit continuation, approximation or unavailability.

# Determinism

Pin dataset, method, precision and applicable seed. Order by authorized dataset, effective cutoff and stable scoped observation key. Record any inherently approximate parallel/backend conformance bounds.

# Resource safety

Use safe Rust. Use bounded views and safe numeric/range checks; keep raw confidential data out of diagnostics.

# Errors

Use typed WrongScope / InvalidDomain / MissingObservation / PrecisionLoss outcomes and retain qualified prior state. Individual statistical components must not fabricate numeric defaults for unsupported results.

# Serialization

Version boundary fields `observation_ref`, `value`, `unit`, `status`, `source_rev`. Keep exact and bounded approximate results, units, effective scope and precision distinct. Missing is not zero or a successful result.

# Testing

**Proposed; NotRun.** Typed samples, observations and provenance (NotRun). Use approved synthetic series [1, Missing, 3, 5] with explicit exclusion of missing and common unit U. Count three eligible, one missing and preserve stable observation IDs. Do not treat missing as zero, and do not silently mix records in a different unit or restricted Book. A trained transform must retain its exact training split and be independently replayable. In a synthetic composition fixture, import each previously qualified child (`censored_observation.rs`, `measurement_reference.rs`, `missing_observation.rs`, `observation.rs`, `observation_interval.rs`, `observation_metadata.rs`, `observation_quality.rs`, `observation_status.rs`, `observation_validation.rs`, `observation_value.rs`, `observation_weight.rs`, `truncated_observation.rs`) from the owner module and compare its typed scope with the declared evidence. A child missing or from an incompatible scope must not silently reappear via a sibling export. Observe no service calls or owner writes when importing this module.

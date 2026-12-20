<!-- Src Foundation interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `assumptions.rs`, `calculation_evidence.rs`, `execution_context.rs`, `limitations.rs`, `method_reference.rs`, `method_version.rs`, `model_reference.rs`, `statistical_context.rs`, `statistical_estimate.rs`, `statistical_method.rs`, `statistical_model.rs`, `statistical_result.rs`. The pinned owner design declares `src/foundation/mod.rs` at line 414.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Expose the declared local contracts (`assumptions`, `calculation_evidence`, `execution_context`, `limitations`, `method_reference`, `method_version`, `model_reference`, `statistical_context`, `statistical_estimate`, `statistical_method`, `statistical_model`, `statistical_result`) without performing a calculation or treating partially covered data as a qualified result. Attach units, purpose, scope, method and data edition. Never convert statistically incomplete coverage into a factual result. Verify the declared composition of these previously qualified child contracts: `assumptions.rs`, `calculation_evidence.rs`, `execution_context.rs`, `limitations.rs`, `method_reference.rs`, `method_version.rs`, `model_reference.rs`, `statistical_context.rs`, `statistical_estimate.rs`, `statistical_method.rs`, `statistical_model.rs`, `statistical_result.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
Qualified observations and registered methods
   ↓
Src Foundation interface composition
   ↓
Statistical result contracts
~~~

# Scalability

No semantic limit is imposed on legitimate foundation data. Respect execution budgets with bounded memory and explicit continuation, approximation or unavailability.

# Determinism

Pin dataset, method, precision and applicable seed. Order by authorized dataset, effective cutoff and stable scoped observation key. Record any inherently approximate parallel/backend conformance bounds.

# Resource safety

Use safe Rust. Use bounded views and safe numeric/range checks; keep raw confidential data out of diagnostics.

# Errors

Use typed WrongScope / InvalidDomain / MissingObservation / PrecisionLoss outcomes and retain qualified prior state. Individual statistical components must not fabricate numeric defaults for unsupported results.

# Serialization

Version boundary fields `request_ref`, `method_rev`, `basis`, `coverage`. Keep exact and bounded approximate results, units, effective scope and precision distinct. Missing is not zero or a successful result.

# Testing

**Proposed; NotRun.** Typed samples, observations and provenance (NotRun). Use approved synthetic series [1, Missing, 3, 5] with explicit exclusion of missing and common unit U. Count three eligible, one missing and preserve stable observation IDs. Do not treat missing as zero, and do not silently mix records in a different unit or restricted Book. A trained transform must retain its exact training split and be independently replayable. For this module, compare closure over `assumptions.rs`, `calculation_evidence.rs`, `execution_context.rs`, `limitations.rs`, `method_reference.rs`, `method_version.rs`, `model_reference.rs`, `statistical_context.rs`, `statistical_estimate.rs`, `statistical_method.rs`, `statistical_model.rs`, `statistical_result.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.

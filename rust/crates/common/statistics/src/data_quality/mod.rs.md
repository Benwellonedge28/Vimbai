<!-- Src Data Quality interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `completeness.rs`, `consistency.rs`, `contamination.rs`, `duplicate_detection.rs`, `measurement_error.rs`, `missingness.rs`, `quality_diagnostics.rs`, `quality_report.rs`, `range_validation.rs`, `sampling_bias.rs`, `selection_bias.rs`, `survivorship_bias.rs`. The pinned owner design declares `src/data_quality/mod.rs` at line 493.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Expose the declared local contracts (`completeness`, `consistency`, `contamination`, `duplicate_detection`, `measurement_error`, `missingness`, `quality_diagnostics`, `quality_report`, `range_validation`, `sampling_bias`, `selection_bias`, `survivorship_bias`) without performing a calculation or treating partially covered data as a qualified result. Attach units, purpose, scope, method and data edition. Never convert statistically incomplete coverage into a factual result. Verify the declared composition of these previously qualified child contracts: `completeness.rs`, `consistency.rs`, `contamination.rs`, `duplicate_detection.rs`, `measurement_error.rs`, `missingness.rs`, `quality_diagnostics.rs`, `quality_report.rs`, `range_validation.rs`, `sampling_bias.rs`, `selection_bias.rs`, `survivorship_bias.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
Authorized bounded data and declared rules
   ↓
Src Data Quality interface composition
   ↓
Qualified data diagnostics
~~~

# Scalability

No semantic limit is imposed on legitimate data quality data. Respect execution budgets with bounded memory and explicit continuation, approximation or unavailability.

# Determinism

Pin dataset, method, precision and applicable seed. Order by authorized dataset, effective cutoff and stable scoped observation key. Record any inherently approximate parallel/backend conformance bounds.

# Resource safety

Use safe Rust. Use bounded views and safe numeric/range checks; keep raw confidential data out of diagnostics.

# Errors

Use typed WrongScope / InvalidDomain / MissingObservation / PrecisionLoss outcomes and retain qualified prior state. Individual statistical components must not fabricate numeric defaults for unsupported results.

# Serialization

Version boundary fields `dataset_ref`, `check`, `scope`, `coverage`, `disposition`. Keep exact and bounded approximate results, units, effective scope and precision distinct. Missing is not zero or a successful result.

# Testing

**Proposed; NotRun.** Typed samples, observations and provenance (NotRun). Use approved synthetic series [1, Missing, 3, 5] with explicit exclusion of missing and common unit U. Count three eligible, one missing and preserve stable observation IDs. Do not treat missing as zero, and do not silently mix records in a different unit or restricted Book. A trained transform must retain its exact training split and be independently replayable. For this module, compare closure over `completeness.rs`, `consistency.rs`, `contamination.rs`, `duplicate_detection.rs`, `measurement_error.rs`, `missingness.rs`, `quality_diagnostics.rs`, `quality_report.rs`, `range_validation.rs`, `sampling_bias.rs`, `selection_bias.rs`, `survivorship_bias.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.

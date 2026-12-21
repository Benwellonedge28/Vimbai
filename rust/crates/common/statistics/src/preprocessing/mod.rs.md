<!-- Src Preprocessing interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `alignment.rs`, `box_cox.rs`, `centering.rs`, `differencing.rs`, `discretisation.rs`, `encoding.rs`, `logarithmic_transform.rs`, `normalisation.rs`, `standardisation.rs`, `transformation.rs`, `trimming.rs`, `winsorisation.rs`, `yeo_johnson.rs`. The pinned owner design declares `src/preprocessing/mod.rs` at line 508.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Expose the declared local contracts (`alignment`, `box_cox`, `centering`, `differencing`, `discretisation`, `encoding`, `logarithmic_transform`, `normalisation`, `standardisation`, `transformation`, `trimming`, `winsorisation`, `yeo_johnson`) without performing a calculation or treating partially covered data as a qualified result. Attach units, purpose, scope, method and data edition. Never convert statistically incomplete coverage into a factual result. Verify the declared composition of these previously qualified child contracts: `alignment.rs`, `box_cox.rs`, `centering.rs`, `differencing.rs`, `discretisation.rs`, `encoding.rs`, `logarithmic_transform.rs`, `normalisation.rs`, `standardisation.rs`, `transformation.rs`, `trimming.rs`, `winsorisation.rs`, `yeo_johnson.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
Qualified source data and fitted transformation parameters
   ↓
Src Preprocessing interface composition
   ↓
Versioned feature views
~~~

# Scalability

No semantic limit is imposed on legitimate preprocessing data. Respect execution budgets with bounded memory and explicit continuation, approximation or unavailability.

# Determinism

Pin dataset, method, precision and applicable seed. Order by authorized dataset, effective cutoff and stable scoped observation key. Record any inherently approximate parallel/backend conformance bounds.

# Resource safety

Use safe Rust. Use bounded views and safe numeric/range checks; keep raw confidential data out of diagnostics.

# Errors

Use typed WrongScope / InvalidDomain / MissingObservation / PrecisionLoss outcomes and retain qualified prior state. Individual statistical components must not fabricate numeric defaults for unsupported results.

# Serialization

Version boundary fields `dataset_ref`, `transform_ref`, `fit_scope`, `unit`, `edition`. Keep exact and bounded approximate results, units, effective scope and precision distinct. Missing is not zero or a successful result.

# Testing

**Proposed; NotRun.** Typed samples, observations and provenance (NotRun). Use approved synthetic series [1, Missing, 3, 5] with explicit exclusion of missing and common unit U. Count three eligible, one missing and preserve stable observation IDs. Do not treat missing as zero, and do not silently mix records in a different unit or restricted Book. A trained transform must retain its exact training split and be independently replayable. For this module, compare closure over `alignment.rs`, `box_cox.rs`, `centering.rs`, `differencing.rs`, `discretisation.rs`, `encoding.rs`, `logarithmic_transform.rs`, `normalisation.rs`, `standardisation.rs`, `transformation.rs`, `trimming.rs`, `winsorisation.rs`, `yeo_johnson.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.

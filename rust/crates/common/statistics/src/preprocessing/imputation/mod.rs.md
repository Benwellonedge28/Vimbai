<!-- Src Preprocessing Imputation interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `imputation_evidence.rs`, `imputation_policy.rs`, `interpolation_imputation.rs`, `mean_imputation.rs`, `median_imputation.rs`, `multiple_imputation.rs`. The pinned owner design declares `src/preprocessing/imputation/mod.rs` at line 524.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Expose the declared local contracts (`imputation_evidence`, `imputation_policy`, `interpolation_imputation`, `mean_imputation`, `median_imputation`, `multiple_imputation`) without performing a calculation or treating partially covered data as a qualified result. Attach units, purpose, scope, method and data edition. Never convert statistically incomplete coverage into a factual result. Verify the declared composition of these previously qualified child contracts: `imputation_evidence.rs`, `imputation_policy.rs`, `interpolation_imputation.rs`, `mean_imputation.rs`, `median_imputation.rs`, `multiple_imputation.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
Authorized missingness and training-only data
   ↓
Src Preprocessing Imputation interface composition
   ↓
Labelled imputed feature values
~~~

# Scalability

No semantic limit is imposed on legitimate preprocessing/imputation data. Respect execution budgets with bounded memory and explicit continuation, approximation or unavailability.

# Determinism

Pin dataset, method, precision and applicable seed. Order by authorized dataset, effective cutoff and stable scoped observation key. Record any inherently approximate parallel/backend conformance bounds.

# Resource safety

Use safe Rust. Use bounded views and safe numeric/range checks; keep raw confidential data out of diagnostics.

# Errors

Use typed WrongScope / InvalidDomain / MissingObservation / PrecisionLoss outcomes and retain qualified prior state. Individual statistical components must not fabricate numeric defaults for unsupported results.

# Serialization

Version boundary fields `dataset_ref`, `imputation_ref`, `status`, `source_cutoff`. Keep exact and bounded approximate results, units, effective scope and precision distinct. Missing is not zero or a successful result.

# Testing

**Proposed; NotRun.** Typed samples, observations and provenance (NotRun). Use approved synthetic series [1, Missing, 3, 5] with explicit exclusion of missing and common unit U. Count three eligible, one missing and preserve stable observation IDs. Do not treat missing as zero, and do not silently mix records in a different unit or restricted Book. A trained transform must retain its exact training split and be independently replayable. For this module, compare closure over `imputation_evidence.rs`, `imputation_policy.rs`, `interpolation_imputation.rs`, `mean_imputation.rs`, `median_imputation.rs`, `multiple_imputation.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.

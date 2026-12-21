<!-- Statistics logarithmic transform contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the logarithmic transform contract for Statistics `preprocessing`. Planned Rust target `src/preprocessing/logarithmic_transform.rs`. The pinned Statistics design declares it at source line 475; this is not an implemented target.

# Does not own

This file does not own access to data, user-level decisions, actuarial/medical evaluation, financial recognition, postings, physical operations, cryptographic analysis or cryptographic randomness. Use only approved qualified statistical inputs and outputs; no policy approval, external dispatch, physical control, or financial effect.

# Invariants

Require eligible positive inputs or approved transform profile; no default shift. Attach units, purpose, scope, method and data edition. Never convert statistically incomplete coverage into a factual result.

# Integration

~~~text
Qualified source data and fitted transformation parameters
   ↓
Statistics logarithmic transform contract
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

**Proposed; NotRun.** **Typed samples, observations and provenance (NotRun).** Use approved synthetic series [1, Missing, 3, 5] with explicit exclusion of missing and common unit U. Count three eligible, one missing and preserve stable observation IDs. Do not treat missing as zero, and do not silently mix records in a different unit or restricted Book. A trained transform must retain its exact training split and be independently replayable. Verify the logarithmic transform result tracks its own scoped evidence; an unavailable owner result stays unresolved.

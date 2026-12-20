<!-- Statistics survivorship bias contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the survivorship bias contract for Statistics `data_quality`. Planned Rust target `src/data_quality/survivorship_bias.rs`. The pinned Statistics design declares it at source line 464; this is not an implemented target.

# Does not own

This file does not own access to data, user-level decisions, actuarial/medical evaluation, financial recognition, postings, physical operations, cryptographic analysis or cryptographic randomness. Use only approved qualified statistical inputs and outputs; no policy approval, external dispatch, physical control, or financial effect.

# Invariants

Retain eligible omitted failures/inactive cases and effects on coverage. Attach units, purpose, scope, method and data edition. Never convert statistically incomplete coverage into a factual result.

# Integration

~~~text
Authorized bounded data and declared rules
   ↓
Statistics survivorship bias contract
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

**Proposed; NotRun.** **Typed samples, observations and provenance (NotRun).** Use approved synthetic series [1, Missing, 3, 5] with explicit exclusion of missing and common unit U. Count three eligible, one missing and preserve stable observation IDs. Do not treat missing as zero, and do not silently mix records in a different unit or restricted Book. A trained transform must retain its exact training split and be independently replayable. Verify the survivorship bias result tracks its own scoped evidence; an unavailable owner result stays unresolved.

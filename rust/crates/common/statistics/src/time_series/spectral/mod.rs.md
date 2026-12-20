<!-- Src Time Series Spectral interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `fourier_reference.rs`, `frequency_analysis.rs`, `periodogram.rs`, `spectral_density.rs`. The pinned owner design declares `src/time_series/spectral/mod.rs` at line 959.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Expose the declared local contracts (`fourier_reference`, `frequency_analysis`, `periodogram`, `spectral_density`) without performing a calculation or treating partially covered data as a qualified result. Attach units, purpose, scope, method and data edition. Never convert statistically incomplete coverage into a factual result. Verify the declared composition of these previously qualified child contracts: `fourier_reference.rs`, `frequency_analysis.rs`, `periodogram.rs`, `spectral_density.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
Approved sampled economic time series
   ↓
Src Time Series Spectral interface composition
   ↓
Spectral summaries
~~~

# Scalability

No semantic limit is imposed on legitimate time series/spectral data. Respect execution budgets with bounded memory and explicit continuation, approximation or unavailability.

# Determinism

Pin dataset, method, precision and applicable seed. Order by approved time scale, known-as-of cutoff, model version and stable observation ID. Record any inherently approximate parallel/backend conformance bounds.

# Resource safety

Use safe Rust. Bind checkpoint and fit to historical edition; reject unavailable predictors and prevent training from evaluation data.

# Errors

Use typed FutureLeakage / Gap / BasisMismatch / LowCoverage outcomes and retain qualified prior state. Individual statistical components must not fabricate numeric defaults for unsupported results.

# Serialization

Version boundary fields `series_ref`, `frequency`, `method`, `window`, `result`. Keep exact and bounded approximate results, units, effective scope and precision distinct. Missing is not zero or a successful result.

# Testing

**Proposed; NotRun.** Known-as-of forecasts (NotRun). Forecast origin t2 may only use observations qualified at t2. Adding actual value 99 at t3 changes evaluation/working views as appropriate but cannot affect the historical t2 forecast. A transformation fitted on a held-out period blocks qualification. Report forecast versus actual, incomplete horizon and unavailable predictor separately. For this module, compare closure over `fourier_reference.rs`, `frequency_analysis.rs`, `periodogram.rs`, `spectral_density.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.

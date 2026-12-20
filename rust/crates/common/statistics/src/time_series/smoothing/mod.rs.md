<!-- Src Time Series Smoothing interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `exponential_smoothing.rs`, `holt.rs`, `holt_winters.rs`, `loess.rs`, `moving_average.rs`, `weighted_moving_average.rs`. The pinned owner design declares `src/time_series/smoothing/mod.rs` at line 910.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Expose the declared local contracts (`exponential_smoothing`, `holt`, `holt_winters`, `loess`, `moving_average`, `weighted_moving_average`) without performing a calculation or treating partially covered data as a qualified result. Attach units, purpose, scope, method and data edition. Never convert statistically incomplete coverage into a factual result. Verify the declared composition of these previously qualified child contracts: `exponential_smoothing.rs`, `holt.rs`, `holt_winters.rs`, `loess.rs`, `moving_average.rs`, `weighted_moving_average.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
Qualified observed series
   ↓
Src Time Series Smoothing interface composition
   ↓
Smoothed descriptive outputs
~~~

# Scalability

No semantic limit is imposed on legitimate time series/smoothing data. Respect execution budgets with bounded memory and explicit continuation, approximation or unavailability.

# Determinism

Pin dataset, method, precision and applicable seed. Order by approved time scale, known-as-of cutoff, model version and stable observation ID. Record any inherently approximate parallel/backend conformance bounds.

# Resource safety

Use safe Rust. Bind checkpoint and fit to historical edition; reject unavailable predictors and prevent training from evaluation data.

# Errors

Use typed FutureLeakage / Gap / BasisMismatch / LowCoverage outcomes and retain qualified prior state. Individual statistical components must not fabricate numeric defaults for unsupported results.

# Serialization

Version boundary fields `series_ref`, `window`, `method`, `fit_cutoff`, `result`. Keep exact and bounded approximate results, units, effective scope and precision distinct. Missing is not zero or a successful result.

# Testing

**Proposed; NotRun.** Known-as-of forecasts (NotRun). Forecast origin t2 may only use observations qualified at t2. Adding actual value 99 at t3 changes evaluation/working views as appropriate but cannot affect the historical t2 forecast. A transformation fitted on a held-out period blocks qualification. Report forecast versus actual, incomplete horizon and unavailable predictor separately. For this module, compare closure over `exponential_smoothing.rs`, `holt.rs`, `holt_winters.rs`, `loess.rs`, `moving_average.rs`, `weighted_moving_average.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.

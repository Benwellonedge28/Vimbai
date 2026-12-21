<!-- Src Time Series interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `autocorrelation.rs`, `expanding_window.rs`, `irregular_series.rs`, `lag.rs`, `lead.rs`, `observation_frequency.rs`, `partial_autocorrelation.rs`, `rolling_window.rs`, `series_alignment.rs`, `time_index.rs`, `time_series_view.rs`. The pinned owner design declares `src/time_series/mod.rs` at line 896.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Expose the declared local contracts (`autocorrelation`, `expanding_window`, `irregular_series`, `lag`, `lead`, `observation_frequency`, `partial_autocorrelation`, `rolling_window`, `series_alignment`, `time_index`, `time_series_view`) without performing a calculation or treating partially covered data as a qualified result. Attach units, purpose, scope, method and data edition. Never convert statistically incomplete coverage into a factual result. Verify the declared composition of these previously qualified child contracts: `autocorrelation.rs`, `expanding_window.rs`, `irregular_series.rs`, `lag.rs`, `lead.rs`, `observation_frequency.rs`, `partial_autocorrelation.rs`, `rolling_window.rs`, `series_alignment.rs`, `time_index.rs`, `time_series_view.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
Qualified ordered observations and Calendar references
   ↓
Src Time Series interface composition
   ↓
Time-indexed statistical data
~~~

# Scalability

No semantic limit is imposed on legitimate time series data. Respect execution budgets with bounded memory and explicit continuation, approximation or unavailability.

# Determinism

Pin dataset, method, precision and applicable seed. Order by approved time scale, known-as-of cutoff, model version and stable observation ID. Record any inherently approximate parallel/backend conformance bounds.

# Resource safety

Use safe Rust. Bind checkpoint and fit to historical edition; reject unavailable predictors and prevent training from evaluation data.

# Errors

Use typed FutureLeakage / Gap / BasisMismatch / LowCoverage outcomes and retain qualified prior state. Individual statistical components must not fabricate numeric defaults for unsupported results.

# Serialization

Version boundary fields `series_ref`, `time_index`, `frequency`, `cutoff`, `coverage`. Keep exact and bounded approximate results, units, effective scope and precision distinct. Missing is not zero or a successful result.

# Testing

**Proposed; NotRun.** Known-as-of forecasts (NotRun). Forecast origin t2 may only use observations qualified at t2. Adding actual value 99 at t3 changes evaluation/working views as appropriate but cannot affect the historical t2 forecast. A transformation fitted on a held-out period blocks qualification. Report forecast versus actual, incomplete horizon and unavailable predictor separately. For this module, compare closure over `autocorrelation.rs`, `expanding_window.rs`, `irregular_series.rs`, `lag.rs`, `lead.rs`, `observation_frequency.rs`, `partial_autocorrelation.rs`, `rolling_window.rs`, `series_alignment.rs`, `time_index.rs`, `time_series_view.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.

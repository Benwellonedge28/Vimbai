<!-- Src Forecasting interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `drift_forecast.rs`, `ensemble_forecast.rs`, `forecast_diagnostics.rs`, `forecast_horizon.rs`, `forecast_origin.rs`, `forecast_reconciliation.rs`, `forecast_request.rs`, `forecast_result.rs`, `hierarchical_forecast.rs`, `model_selection.rs`, `naive_forecast.rs`, `prediction_interval.rs`, `probabilistic_forecast.rs`, `quantile_forecast.rs`, `scenario_forecast.rs`, `seasonal_naive.rs`, `trend_forecast.rs`. The pinned owner design declares `src/forecasting/mod.rs` at line 966.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Expose the declared local contracts (`drift_forecast`, `ensemble_forecast`, `forecast_diagnostics`, `forecast_horizon`, `forecast_origin`, `forecast_reconciliation`, `forecast_request`, `forecast_result`, `hierarchical_forecast`, `model_selection`, `naive_forecast`, `prediction_interval`, `probabilistic_forecast`, `quantile_forecast`, `scenario_forecast`, `seasonal_naive`, `trend_forecast`) without performing a calculation or treating partially covered data as a qualified result. Attach units, purpose, scope, method and data edition. Never convert statistically incomplete coverage into a factual result. Verify the declared composition of these previously qualified child contracts: `drift_forecast.rs`, `ensemble_forecast.rs`, `forecast_diagnostics.rs`, `forecast_horizon.rs`, `forecast_origin.rs`, `forecast_reconciliation.rs`, `forecast_request.rs`, `forecast_result.rs`, `hierarchical_forecast.rs`, `model_selection.rs`, `naive_forecast.rs`, `prediction_interval.rs`, `probabilistic_forecast.rs`, `quantile_forecast.rs`, `scenario_forecast.rs`, `seasonal_naive.rs`, `trend_forecast.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
Authorized historical observations and scenarios
   ↓
Src Forecasting interface composition
   ↓
Forecast data only
~~~

# Scalability

No semantic limit is imposed on legitimate forecasting data. Respect execution budgets with bounded memory and explicit continuation, approximation or unavailability.

# Determinism

Pin dataset, method, precision and applicable seed. Order by approved time scale, known-as-of cutoff, model version and stable observation ID. Record any inherently approximate parallel/backend conformance bounds.

# Resource safety

Use safe Rust. Bind checkpoint and fit to historical edition; reject unavailable predictors and prevent training from evaluation data.

# Errors

Use typed FutureLeakage / Gap / BasisMismatch / LowCoverage outcomes and retain qualified prior state. Individual statistical components must not fabricate numeric defaults for unsupported results.

# Serialization

Version boundary fields `forecast_ref`, `origin`, `cutoff`, `horizon`, `coverage`. Keep exact and bounded approximate results, units, effective scope and precision distinct. Missing is not zero or a successful result.

# Testing

**Proposed; NotRun.** Known-as-of forecasts (NotRun). Forecast origin t2 may only use observations qualified at t2. Adding actual value 99 at t3 changes evaluation/working views as appropriate but cannot affect the historical t2 forecast. A transformation fitted on a held-out period blocks qualification. Report forecast versus actual, incomplete horizon and unavailable predictor separately. For this module, compare closure over `drift_forecast.rs`, `ensemble_forecast.rs`, `forecast_diagnostics.rs`, `forecast_horizon.rs`, `forecast_origin.rs`, `forecast_reconciliation.rs`, `forecast_request.rs`, `forecast_result.rs`, `hierarchical_forecast.rs`, `model_selection.rs`, `naive_forecast.rs`, `prediction_interval.rs`, `probabilistic_forecast.rs`, `quantile_forecast.rs`, `scenario_forecast.rs`, `seasonal_naive.rs`, `trend_forecast.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.

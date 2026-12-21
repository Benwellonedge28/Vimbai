<!-- Statistics hierarchical forecast contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the hierarchical forecast contract for Statistics `forecasting`. Planned Rust target `src/forecasting/hierarchical_forecast.rs`. The pinned Statistics design declares it at source line 940; this is not an implemented target.

# Does not own

This file does not own access to data, user-level decisions, actuarial/medical evaluation, financial recognition, postings, physical operations, cryptographic analysis or cryptographic randomness. Use only approved qualified statistical inputs and outputs; no policy approval, external dispatch, physical control, or financial effect.

# Invariants

Keep disjoint hierarchy and reconcile approved totals without overwrites. Attach units, purpose, scope, method and data edition. Never convert statistically incomplete coverage into a factual result.

# Integration

~~~text
Authorized historical observations and scenarios
   ↓
Statistics hierarchical forecast contract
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

**Proposed; NotRun.** **Known-as-of forecasts (NotRun).** Forecast origin t2 may only use observations qualified at t2. Adding actual value 99 at t3 changes evaluation/working views as appropriate but cannot affect the historical t2 forecast. A transformation fitted on a held-out period blocks qualification. Report forecast versus actual, incomplete horizon and unavailable predictor separately. Verify the hierarchical forecast result tracks its own scoped evidence; an unavailable owner result stays unresolved.

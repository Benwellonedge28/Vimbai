<!-- Src Anomaly interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `anomaly_explanation.rs`, `anomaly_score.rs`, `anomaly_threshold.rs`, `change_point_detection.rs`, `cumulative_sum_detection.rs`, `distribution_detection.rs`, `interquartile_detection.rs`, `modified_z_score.rs`, `residual_detection.rs`, `seasonal_anomaly.rs`, `z_score.rs`. The pinned owner design declares `src/anomaly/mod.rs` at line 1142.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Expose the declared local contracts (`anomaly_explanation`, `anomaly_score`, `anomaly_threshold`, `change_point_detection`, `cumulative_sum_detection`, `distribution_detection`, `interquartile_detection`, `modified_z_score`, `residual_detection`, `seasonal_anomaly`, `z_score`) without performing a calculation or treating partially covered data as a qualified result. Attach units, purpose, scope, method and data edition. Never convert statistically incomplete coverage into a factual result. Verify the declared composition of these previously qualified child contracts: `anomaly_explanation.rs`, `anomaly_score.rs`, `anomaly_threshold.rs`, `change_point_detection.rs`, `cumulative_sum_detection.rs`, `distribution_detection.rs`, `interquartile_detection.rs`, `modified_z_score.rs`, `residual_detection.rs`, `seasonal_anomaly.rs`, `z_score.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
Qualified approved measured series
   ↓
Src Anomaly interface composition
   ↓
Statistical anomaly flags
~~~

# Scalability

No semantic limit is imposed on legitimate anomaly data. Respect execution budgets with bounded memory and explicit continuation, approximation or unavailability.

# Determinism

Pin dataset, method, precision and applicable seed. Order by approved time scale, known-as-of cutoff, model version and stable observation ID. Record any inherently approximate parallel/backend conformance bounds.

# Resource safety

Use safe Rust. Bind checkpoint and fit to historical edition; reject unavailable predictors and prevent training from evaluation data.

# Errors

Use typed FutureLeakage / Gap / BasisMismatch / LowCoverage outcomes and retain qualified prior state. Individual statistical components must not fabricate numeric defaults for unsupported results.

# Serialization

Version boundary fields `series_ref`, `method`, `threshold`, `score`, `qualification`. Keep exact and bounded approximate results, units, effective scope and precision distinct. Missing is not zero or a successful result.

# Testing

**Proposed; NotRun.** Known-as-of forecasts (NotRun). Forecast origin t2 may only use observations qualified at t2. Adding actual value 99 at t3 changes evaluation/working views as appropriate but cannot affect the historical t2 forecast. A transformation fitted on a held-out period blocks qualification. Report forecast versus actual, incomplete horizon and unavailable predictor separately. For this module, compare closure over `anomaly_explanation.rs`, `anomaly_score.rs`, `anomaly_threshold.rs`, `change_point_detection.rs`, `cumulative_sum_detection.rs`, `distribution_detection.rs`, `interquartile_detection.rs`, `modified_z_score.rs`, `residual_detection.rs`, `seasonal_anomaly.rs`, `z_score.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.

<!-- Stationarity module composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the time series / stationarity module surface contract for Statistics `time_series/stationarity`. The pinned owner design declares `src/time_series/stationarity/mod.rs` at line 928.

# Does not own

This file does not own access to data, user-level decisions, actuarial/medical evaluation, financial recognition, postings, physical operations, cryptographic analysis or cryptographic randomness. Use only approved qualified statistical inputs and outputs.

# Invariants

Expose the declared local contracts (`augmented_dickey_fuller`, `kpss`, `structural_break`, `unit_root`) without performing a calculation or treating partially covered data as a qualified result. Attach units, purpose, scope, method and data edition. Never convert statistically incomplete coverage into a factual result. Verify these unchanged named child design contracts: `augmented_dickey_fuller.rs`, `kpss.rs`, `structural_break.rs`, `unit_root.rs`. This composition does not create a new owner or promote a partial result.

# Integration

~~~text
Qualified ordered sample and declared lag model
   ↓
Stationarity module composition
   ↓
Stationarity diagnostics
~~~

# Scalability

No semantic limit is imposed on legitimate time series/stationarity data. Respect execution budgets with bounded memory and explicit continuation, approximation or unavailability.

# Determinism

Pin dataset, method, precision and applicable seed. Order by approved time scale, known-as-of cutoff, model version and stable observation ID. Record any inherently approximate parallel/backend conformance bounds.

# Resource safety

Use safe Rust. Bind checkpoint and fit to historical edition; reject unavailable predictors and prevent training from evaluation data.

# Errors

Use typed FutureLeakage / Gap / BasisMismatch / LowCoverage outcomes and retain qualified prior state. Individual statistical components must not fabricate numeric defaults for unsupported results.

# Serialization

Version boundary fields `test_ref`, `series_ref`, `lags`, `statistic`, `qualification`. Keep exact and bounded approximate results, units, effective scope and precision distinct. Missing is not zero or a successful result.

# Testing

**Proposed; NotRun.** Known-as-of forecasts (NotRun). Forecast origin t2 may only use observations qualified at t2. Adding actual value 99 at t3 changes evaluation/working views as appropriate but cannot affect the historical t2 forecast. A transformation fitted on a held-out period blocks qualification. Report forecast versus actual, incomplete horizon and unavailable predictor separately. Exercise `augmented_dickey_fuller.rs`, `kpss.rs`, `structural_break.rs`, `unit_root.rs` with an isolated module reader: require the same scoped results as the child fixtures and leave unavailable prerequisites incomplete. Import alone causes no source write.

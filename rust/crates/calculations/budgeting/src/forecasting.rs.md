# Metric forecasting and uncertainty

Pinned source: [rust/crates/calculations/budgeting/src/forecasting.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/calculations/budgeting/src/forecasting.rs). Git blob `54d2d4e35b38306350987b5dce477c9c7f0ca8e9`.

**Observed at the pin.** forecast_metric repeats last value for short series, selects linear when R² clears threshold0.7 else smoothing alpha0.3, and reports 1.96-standard-error bands.

**Implementation and preservation contract.** Retain method labels, legacy bands and extrapolation basis; not guaranteed forecasting performance or posting.

**Acceptance and floor.** Short fixture 12,12; known linear fixture50,60 and R²1; exponential fixture36.32,46.68 with lower bounds4.08,14.44.

Design only. Runtime evidence: NotRun. See the [pass summary](../../../../../review/BATCH-096-CALCULATIONS-COVERAGE.md).

# Weighted scorecard parity

Pinned source: [rust/crates/calculations/performance_measures/src/scorecard.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/calculations/performance_measures/src/scorecard.rs). Git blob `1a83ac6e95fa8fc4e3ff82cc07ee6b0dd9cf5d07`.

**Observed at the pin.** score has four fixed perspectives, unknown bucket defaults financial, weighted score legacy scaling, overall divided by four, action trigger below80 achievement and warning below70 overall.

**Implementation and preservation contract.** Preserve wire rounding and documented scale behavior for old interface. Corrected scale or qualified governance metrics require explicit version and coverage.

**Acceptance and floor.** Empty perspective and zero weight stay visible; 79 vs 80 boundary, unknown perspective and existing scale-error fixture remain distinguishable.

Design only. Runtime evidence: NotRun. See the [pass summary](../../../../../review/BATCH-096-CALCULATIONS-COVERAGE.md).

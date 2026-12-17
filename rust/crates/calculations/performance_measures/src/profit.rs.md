# Unrounded profit comparison

Pinned source: [rust/crates/calculations/performance_measures/src/profit.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/calculations/performance_measures/src/profit.rs). Git blob `a02aa8cd154a6cfc450ad20d49e9b8cff50207e4`.

**Observed at the pin.** calculate computes revenue minus costs and margin for positive revenue; cash-flow difference, average profits, tax-rate input and two-project comparison are distinct helpers.

**Implementation and preservation contract.** Preserve unrounded legacy f64 results and denominator/empty guards. This is neither a posted result, qualified tax liability, nor a recommendation based on provenance.

**Acceptance and floor.** 100 minus72 returns profit28 with existing ratio; zero revenue, empty averaging and tie comparison tested independently.

Design only. Runtime evidence: NotRun. See the [pass summary](../../../../../review/BATCH-096-CALCULATIONS-COVERAGE.md).

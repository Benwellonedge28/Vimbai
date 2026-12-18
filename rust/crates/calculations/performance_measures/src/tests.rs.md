# Performance parity tests

Pinned source: [rust/crates/calculations/performance_measures/src/tests.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/calculations/performance_measures/src/tests.rs). Git blob `82fca7b88f2332549a67ad10b495ecbd999680b9`.

**Observed at the pin.** Tests cover six service fixtures, scorecard and hedge scale quirks, inclusive controls bands, profit unrounded, inventory method differences, NRV and spot fallback.

**Implementation and preservation contract.** Keep tests that pin compatibility including counterintuitive outcomes. Do not convert static presence of tests into a passing candidate.

**Acceptance and floor.** Run exact candidate test with isolation; report each named parity family and explicit failures rather than a claimed suite result.

Design only. Runtime evidence: NotRun. See the [pass summary](../../../../../review/BATCH-096-CALCULATIONS-COVERAGE.md).

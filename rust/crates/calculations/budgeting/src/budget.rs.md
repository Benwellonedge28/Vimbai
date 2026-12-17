# Budget and variance models

Pinned source: [rust/crates/calculations/budgeting/src/budget.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/calculations/budgeting/src/budget.rs). Git blob `e975c9bd05bd7aefe245fb3d684641b2b3dd7460`.

**Observed at the pin.** prepare_budget derives gross profit and EBITDA; monitor_budget uses actual−budget and zero-budget percentage fallback; generate_forecast compounds the historical sum with default growth0.03 and seasonal factor1.

**Implementation and preservation contract.** Keep float math, threshold and forecast-default compatibility separate. Analysis is not authority to spend, post or determine cash.

**Acceptance and floor.** Revenue1000000 costs600000 and opex250000 gives gross400000 EBITDA150000; 1040 actual against1000 on_track,1060 attention_needed, zero budget yields zero percentage.

Design only. Runtime evidence: NotRun. See the [pass summary](../../../../../review/BATCH-096-CALCULATIONS-COVERAGE.md).

# Flexible budgets and variance signs

Pinned source: [rust/crates/calculations/budgeting/src/flexible.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/calculations/budgeting/src/flexible.rs). Git blob `2c8b6c60ff689279c0c25478c31d9c7c0f4c74de`.

**Observed at the pin.** flex_budget, flex_multi_level, flex_variance_analysis, flexed_cost_per_unit and prepare_flexed handle activity flex and endpoint-specific cost/revenue direction.

**Implementation and preservation contract.** Preserve distinct signs and zero-denominator semantics; reject no basis where legacy rejects. No budget authority inferred.

**Acceptance and floor.** flex_budget fixture12000 and zero activity reject; multilevel5000 fixed plus4800 variable gives9800; spending−800 activity800, cost/unit zero denominator returns0.

Design only. Runtime evidence: NotRun. See the [pass summary](../../../../../review/BATCH-096-CALCULATIONS-COVERAGE.md).

# Actual cost model and favorable signs

Pinned source: [rust/crates/calculations/cost_accounting/src/actual_cost.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/calculations/cost_accounting/src/actual_cost.rs). Git blob `3b8c47bd8f12d8692f0d15c7b8b4d14e62060ba9`.

**Observed at the pin.** actual_material_cost and actual_labour_cost multiply quantity by rate; total_actual_cost sums sections; compare_actual_to_budget uses budget less actual.

**Implementation and preservation contract.** Preserve favorable sign and supplied-component categories. Actual label not independent observed consumption.

**Acceptance and floor.** 200+450+350=1000, budget1000 actual900 gives +100 and actual1100 gives −100.

Design only. Runtime evidence: NotRun. See the [pass summary](../../../../../review/BATCH-098-CALCULATIONS-COVERAGE.md).

# Budgeted and flexible cost estimates

Pinned source: [rust/crates/calculations/cost_accounting/src/budgeted_cost.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/calculations/cost_accounting/src/budgeted_cost.rs). Git blob `84636a26f031479f7c881de865fbdd1d36f4f096`.

**Observed at the pin.** create_budgeted_cost and total_budget aggregate input; flexible_budget and compare_output use opposite variance ordering; breakdown requires percentages near100.

**Implementation and preservation contract.** Retain endpoint-specific signs and tolerance, no real budget permission.

**Acceptance and floor.** 1000 to1200 at5 shows +1000 flex; compare1000 to900 at4 +400; 100.005 accepted and100.02 rejected.

Design only. Runtime evidence: NotRun. See the [pass summary](../../../../../review/BATCH-098-CALCULATIONS-COVERAGE.md).

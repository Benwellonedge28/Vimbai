# Standard cost and favorable signs

Pinned source: [rust/crates/calculations/cost_accounting/src/standard_cost.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/calculations/cost_accounting/src/standard_cost.rs). Git blob `a09a96980cde4d485101cbc4dae926b11edd8da2`.

**Observed at the pin.** Standards multiply price/rate by quantity/hours/activity; per-unit rounds with Common py_round2 and nonpositive unit guard; variance standard−actual.

**Implementation and preservation contract.** Keep signs, shared rounding and no implicit payroll or journal authorization.

**Acceptance and floor.** Per-unit4600/999 to two decimals, units0 and variance positive/negative/zero.

Design only. Runtime evidence: NotRun. See the [pass summary](../../../../../review/BATCH-098-CALCULATIONS-COVERAGE.md).

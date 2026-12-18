# Floating target-cost compatibility

Pinned source: [rust/crates/calculations/cost_accounting/src/target_costing.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/calculations/cost_accounting/src/target_costing.rs). Git blob `7f3060d558f68d68cb49ebcb6c6866286b42b554`.

**Observed at the pin.** calculate_target_cost subtracts desired margin, guards zero current denominator and treats reductions up to30 percent feasible; component proportions use component totals.

**Implementation and preservation contract.** Preserve legacy float surface independently of decimal target_cost. No funding qualification.

**Acceptance and floor.** Reduction just above/equal30 percent, zero current cost and component-share response.

Design only. Runtime evidence: NotRun. See the [pass summary](../../../../../review/BATCH-098-CALCULATIONS-COVERAGE.md).

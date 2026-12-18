# Cost of capital facade

Pinned source: [rust/crates/calculations/cost_accounting/src/cost_of_capital.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/calculations/cost_accounting/src/cost_of_capital.rs). Git blob `66581c695c3ebfdc21ceb5a9472e24d24e28f2a0`.

**Observed at the pin.** Reexports capital_returns arithmetic and provides static standard_rates descriptions.

**Implementation and preservation contract.** Keep one implementation owner and label static descriptions as not recent rates or investment advice.

**Acceptance and floor.** Compare reexports and direct calls; repeated table output deterministic.

Design only. Runtime evidence: NotRun. See the [pass summary](../../../../../review/BATCH-098-CALCULATIONS-COVERAGE.md).

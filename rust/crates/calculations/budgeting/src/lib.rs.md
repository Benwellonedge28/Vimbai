# Budgeting package export seam

Pinned source: [rust/crates/calculations/budgeting/src/lib.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/calculations/budgeting/src/lib.rs). Git blob `2720f80167ccbab099d0331cd4dde46c64f73dae`.

**Observed at the pin.** Exports budget, capex, cash, flexible, forecasting, master, zero_based and selected root interfaces.

**Implementation and preservation contract.** Preserve module paths and root exports; remain pure, not a second owner of appropriations or Book balance.

**Acceptance and floor.** Compile consumer import of prepare_master_budget with existing request/result and independent metric forecast path.

Design only. Runtime evidence: NotRun. See the [pass summary](../../../../../review/BATCH-096-CALCULATIONS-COVERAGE.md).

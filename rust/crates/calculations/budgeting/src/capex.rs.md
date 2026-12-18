# Prioritized capital budget

Pinned source: [rust/crates/calculations/budgeting/src/capex.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/calculations/budgeting/src/capex.rs). Git blob `4b420ec338b543c2a9b04b4029b413d8ebcd610c`.

**Observed at the pin.** prepare_capex_budget funds whole investments in ascending priority using Common Money; deferred when budget insufficient. Expected ROI averages all submitted projects.

**Implementation and preservation contract.** Preserve difference between funded payback and all-project ROI and exact conversion; output not commitment.

**Acceptance and floor.** Pinned fixture funds B not A, B payback3 and ROI66.67; aggregate expected58.33. Funded zero return reports payback0 and ROI−100.

Design only. Runtime evidence: NotRun. See the [pass summary](../../../../../review/BATCH-096-CALCULATIONS-COVERAGE.md).

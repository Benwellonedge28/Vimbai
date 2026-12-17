# Group loss and savings model

Pinned source: [rust/crates/calculations/tax/src/group.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/calculations/tax/src/group.rs). Git blob `5f95464e6c2f1e79100e8e1ca386f819752eed1a`.

**Observed at the pin.** consolidate_group_tax aggregates supplied incomes, floors total at zero, applies supplied rate and floors savings calculation.

**Implementation and preservation contract.** Retain legacy modeled offsets without certifying perimeter, eligible relief or payment.

**Acceptance and floor.** Positive income plus loss reduces modeled base; all loss gives zero; savings never negative.

Design only. Runtime evidence: NotRun. See the [pass summary](../../../../../review/BATCH-099-CALCULATIONS-COVERAGE.md).

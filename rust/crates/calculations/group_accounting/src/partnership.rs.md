# Profit allocation math

Pinned source: [rust/crates/calculations/group_accounting/src/partnership.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/calculations/group_accounting/src/partnership.rs). Git blob `90f90965c26fdcfa97085e52c1286d58759eb005`.

**Observed at the pin.** allocate deducts salary and interest, floors residual at zero, uses equal share when all percentages zero and nonempty.

**Implementation and preservation contract.** Preserve legacy no loss allocation and fallback without implying actual partner terms or rights.

**Acceptance and floor.** Equal split if no shares and residual positive; loss produces zero residual while salary/interest preserved.

Design only. Runtime evidence: NotRun. See the [pass summary](../../../../../review/BATCH-097-CALCULATIONS-COVERAGE.md).

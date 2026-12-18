# Typed combination allocation

Pinned source: [rust/crates/calculations/group_accounting/src/combination.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/calculations/group_accounting/src/combination.rs). Git blob `bc794d3c822b38c0acc8dc7467bdc75df08c947e`.

**Observed at the pin.** acquire derives identified net assets, goodwill and nonnegative bargain, conditionally emits allocation goodwill.

**Implementation and preservation contract.** Preserve typed shape and distinguish suppressed row from computed total. No acquisition or journal proof.

**Acceptance and floor.** Consideration120 assets100 liabilities20 gives modeled goodwill40 regardless row toggle; consideration70 gives bargain10.

Design only. Runtime evidence: NotRun. See the [pass summary](../../../../../review/BATCH-097-CALCULATIONS-COVERAGE.md).

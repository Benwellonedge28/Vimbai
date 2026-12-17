# Goodwill impairment estimate

Pinned source: [rust/crates/calculations/group_accounting/src/impairment.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/calculations/group_accounting/src/impairment.rs). Git blob `d88f24ebd5f0d93e52f84c6e4e341dcbd8c4fc76`.

**Observed at the pin.** test chooses recoverable amount by TestMethod and floors impairment at zero, applying first to goodwill and remainder to other assets.

**Implementation and preservation contract.** Preserve method and split; do not qualify forecast or post.

**Acceptance and floor.** Carrying100 recoverable70 goodwill20 gives 30 split20/10; recoverable110 gives zero.

Design only. Runtime evidence: NotRun. See the [pass summary](../../../../../review/BATCH-097-CALCULATIONS-COVERAGE.md).

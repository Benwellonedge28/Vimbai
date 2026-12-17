# Caller-sourced group model

Pinned source: [rust/crates/calculations/group_accounting/src/consolidation.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/calculations/group_accounting/src/consolidation.rs). Git blob `cca1fc8106b0b4c21c4784b2cc164b4a22e619aa`.

**Observed at the pin.** consolidate combines supplied parent, weighted subsidiaries, intercompany adjustments and averaged NCI, without fabricated parent/cash-flow/split output.

**Implementation and preservation contract.** Preserve caller-sourced behavior; do not infer verified elimination/perimeter or authorize posting.

**Acceptance and floor.** Vary parent, add a subsidiary and internal sale, compare qualification basis separately.

Design only. Runtime evidence: NotRun. See the [pass summary](../../../../../review/BATCH-097-CALCULATIONS-COVERAGE.md).

# Catalogue parity tests

Pinned source: [rust/xtask/tests/catalog_is_current.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/xtask/tests/catalog_is_current.rs). Git blob `9ffe1b58b8604cbe58fc7628ea578dfbd0b21e80`.

**Observed at the pin.** Tests assert exact gateway paths and ports, per-service ownership, committed generator output, readme accuracy and required checkout history.

**Implementation and preservation contract.** Retain history prerequisite and generator parity; do not normalize stale committed files as passing.

**Acceptance and floor.** Missing owner, duplicated route and stale generated domain file remain distinct failures.

Design only. Runtime evidence: NotRun. See the [pass summary](../../../review/BATCH-095-XTASK-COVERAGE.md).

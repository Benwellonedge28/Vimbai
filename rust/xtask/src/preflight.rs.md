# Local preflight versus CI command list

Pinned source: [rust/xtask/src/preflight.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/xtask/src/preflight.rs). Git blob `366e624a99aa46547b31c1840f55faabb59d6cac`.

**Observed at the pin.** checks_in_workflows and checks_in_preflight identify supported cargo, go, dart and flutter verdict commands; checks_missing_from_preflight compares coverage.

**Implementation and preservation contract.** Keep textual checks and required non-empty evidence. Separate command presence from a run receipt, exact parameters and candidate outcomes.

**Acceptance and floor.** CI-only flutter analyze or format is reported; matching command names never count as actual execution.

Design only. Runtime evidence: NotRun. See the [pass summary](../../../review/BATCH-095-XTASK-COVERAGE.md).

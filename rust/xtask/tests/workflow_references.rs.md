# Workflow reference fixtures

Pinned source: [rust/xtask/tests/workflow_references.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/xtask/tests/workflow_references.rs). Git blob `8c8b3b54897ecf1c0d881bd0b1c0d1528bf4692c`.

**Observed at the pin.** Tests known job/action references, deleted dependency job and no-jobs workflow.

**Implementation and preservation contract.** Preserve negative fixtures; text checks are not valid YAML certification or execution evidence.

**Acceptance and floor.** Missing needs job and absent jobs block produce separate errors; compare with actual pipeline candidate later.

Design only. Runtime evidence: NotRun. See the [pass summary](../../../review/BATCH-095-XTASK-COVERAGE.md).

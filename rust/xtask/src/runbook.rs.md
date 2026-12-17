# Runbook and configured setting names

Pinned source: [rust/xtask/src/runbook.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/xtask/src/runbook.rs). Git blob `46647031f7b3e2be86d0d1caeb94144e59a90f32`.

**Observed at the pin.** settings_the_code_reads, settings_the_runbook_names, unknown_settings and runbook_is_missing compare recognized names and missing page.

**Implementation and preservation contract.** Static name matching does not verify secret values, runtime configuration or deployment. Preserve missing-page separately from unknown-name output.

**Acceptance and floor.** Absent runbook and undeclared setting cases should not pass on empty inventory.

Design only. Runtime evidence: NotRun. See the [pass summary](../../../review/BATCH-095-XTASK-COVERAGE.md).

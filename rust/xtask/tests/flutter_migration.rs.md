# Flutter P7 migration tests

Pinned source: [rust/xtask/tests/flutter_migration.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/xtask/tests/flutter_migration.rs). Git blob `11f13c4e29ecfacc671f4292cfa562ceed518233`.

**Observed at the pin.** Tests check legacy folders, tracked baseline, dangling import and per-feature parts, and file survival.

**Implementation and preservation contract.** Keep existing baseline as evidence, not adjustable to hide missing files. Flutter runtime and persistence are separate.

**Acceptance and floor.** Moved file with stale import and removed file without mapping must not pass.

Design only. Runtime evidence: NotRun. See the [pass summary](../../../review/BATCH-095-XTASK-COVERAGE.md).

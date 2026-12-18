# Flutter source and migration inventory

Pinned source: [rust/xtask/src/flutter.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/xtask/src/flutter.rs). Git blob `b96bffc9ee7265be1ef5dd7843059043ed969c3f`.

**Observed at the pin.** leftovers, baseline, regressions, retired_baseline_entries, dangling_imports and features describe legacy layer migration and feature subparts; identity_reads_no_radio checks selected identity paths.

**Implementation and preservation contract.** Keep exact P7 baseline and feature part rules. Static file and import checks do not establish build, key custody, or Android restart success.

**Acceptance and floor.** Add legacy folder file, remove import target, and retire baseline path; compare separate immutable findings.

Design only. Runtime evidence: NotRun. See the [pass summary](../../../review/BATCH-095-XTASK-COVERAGE.md).

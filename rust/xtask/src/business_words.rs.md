# Book-owned chart vocabulary guard

Pinned source: [rust/xtask/src/business_words.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/xtask/src/business_words.rs). Git blob `1cbebc46ca20471d91430919afe8aff924680ead`.

**Observed at the pin.** numbers_by_file detects numeric chart references with the starting chart and STILL_NUMBERED baseline distinguished.

**Implementation and preservation contract.** Keep the explicit starting-chart exception and exact tolerated counts; don't normalize arbitrary new chart IDs into defaults.

**Acceptance and floor.** Add one recognized hardcoded account outside chart; stale tolerance remains an actionable owner review and not an excuse to add more.

Design only. Runtime evidence: NotRun. See the [pass summary](../../../review/BATCH-095-XTASK-COVERAGE.md).

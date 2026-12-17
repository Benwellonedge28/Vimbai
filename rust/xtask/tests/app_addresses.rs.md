# App address source fixtures

Pinned source: [rust/xtask/tests/app_addresses.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/xtask/tests/app_addresses.rs). Git blob `629d85c609833182024781013283d510b2ced5e6`.

**Observed at the pin.** Tests check every called prefix and method/path is served/open, and scan isn't empty.

**Implementation and preservation contract.** Keep both prefix and per-address failures independent; no live connectivity assertion.

**Acceptance and floor.** Unanswered method and omitted route trigger respective tests, not merely a prefix check.

Design only. Runtime evidence: NotRun. See the [pass summary](../../../review/BATCH-095-XTASK-COVERAGE.md).

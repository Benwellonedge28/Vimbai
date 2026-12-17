# Substantive testing misstatement projection

Pinned source: [rust/crates/calculations/advisory/src/substantive_testing.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/calculations/advisory/src/substantive_testing.rs). Git blob `c25c34127e4550a9077d933a87e03837e16689cf`.

**Observed at the pin.** evaluate returns JSON Result and accumulates decimal misstatements, projects by population/sample, with legacy qualified outcome threshold at tenth of configured amount.

**Implementation and preservation contract.** Preserve labels and missing sample behavior without claiming an actual audit opinion or adjusting balances.

**Acceptance and floor.** 10 items over sample4 gives factor2.5; exact large-value sum and threshold-tenth boundaries, missing sample case.

Design only. Runtime evidence: NotRun. See the [pass summary](../../../../../review/BATCH-096-CALCULATIONS-COVERAGE.md).

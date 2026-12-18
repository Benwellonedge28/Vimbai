# Book-owned policy checks

Pinned source: [rust/xtask/src/book_policy.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/xtask/src/book_policy.rs). Git blob `866c37014eb269771f05d450e91121b7488f7bba`.

**Observed at the pin.** check loads strict JSON, parses configured production roots with syn, tracks stale exceptions and compares progress fields both ways.

**Implementation and preservation contract.** Preserve explicit justified exemptions and progress compatibility; parser/rules/empty-scan failures are not clean results. Static scope is not runtime approval.

**Acceptance and floor.** Missing root, malformed rules, stale exception and separately added/missing response fields each fail appropriately.

Design only. Runtime evidence: NotRun. See the [pass summary](../../../review/BATCH-095-XTASK-COVERAGE.md).

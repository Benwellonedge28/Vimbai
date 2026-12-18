# Domain doc coverage fixtures

Pinned source: [rust/xtask/tests/domain_docs.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/xtask/tests/domain_docs.rs). Git blob `597dca898e57b342e9c8d235ae5dabcc66afa7f1`.

**Observed at the pin.** Tests keep one nonstub domain page per service, no duplicate domain ownership, nonempty scan and Payments POS-only wording.

**Implementation and preservation contract.** Preserve existing docs expectations; these checks do not claim complete implementation for every text assertion.

**Acceptance and floor.** Stub page, stale mapping, duplicate domain and missing POS-only policy wording yield findings.

Design only. Runtime evidence: NotRun. See the [pass summary](../../../review/BATCH-095-XTASK-COVERAGE.md).

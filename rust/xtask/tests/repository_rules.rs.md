# Repository structure rule suite

Pinned source: [rust/xtask/tests/repository_rules.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/xtask/tests/repository_rules.rs). Git blob `3082c6402b169abca0c2ea4ca4402be28ea11d4a`.

**Observed at the pin.** Tests adapter leakage, service naming, safe roots/tests, server layers, duplicate paths/calculators, deployment and resurrected duplicates.

**Implementation and preservation contract.** Preserve each standing rule and its own proof tier; do not weaken tests to tolerate new undocumented divergence.

**Acceptance and floor.** Stray store service, duplicated service and missing safety root fail independently under controlled fixtures.

Design only. Runtime evidence: NotRun. See the [pass summary](../../../review/BATCH-095-XTASK-COVERAGE.md).

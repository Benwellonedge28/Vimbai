# Isolated Postgres test schema support

Pinned source: [rust/tests/support/src/lib.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/tests/support/src/lib.rs). Git blob `330ed0d863162aac2f7be5b630e1d0070397d82f`.

**Observed at the pin.** TestSchema provisions unique disposable schema, bounds setup retries, drops on scope exit; environment-based dependency can result in skip.

**Implementation and preservation contract.** Never target production; distinguish environment absence/setup failure from executed Pass. Test credential values are not permit to disclose or reuse secrets.

**Acceptance and floor.** No configured server yields no live proof; two test schemas isolated; failure before test or teardown recorded distinctly.

Design only. Runtime evidence: NotRun. See the [pass summary](../../../../review/BATCH-100-CALCULATIONS-COVERAGE.md).

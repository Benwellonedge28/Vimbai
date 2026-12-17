# Filing status and penalty exposure

Pinned source: [rust/crates/calculations/tax/src/filings.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/calculations/tax/src/filings.rs). Git blob `1d0b89c57eacc1e5b63dbaa23402785801d8e3a6`.

**Observed at the pin.** assess treats absent submitted as pending and sums outstanding penalties; all submitted emits a sentence instead of empty set.

**Implementation and preservation contract.** Keep sentinel and scope, no proof of actual filing or refund.

**Acceptance and floor.** Pending and submitted same penalty, only pending counted; all submitted returns sentinel.

Design only. Runtime evidence: NotRun. See the [pass summary](../../../../../review/BATCH-099-CALCULATIONS-COVERAGE.md).

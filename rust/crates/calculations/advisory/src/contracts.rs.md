# Construction contract advisory

Pinned source: [rust/crates/calculations/advisory/src/contracts.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/calculations/advisory/src/contracts.rs). Git blob `7cdf42262de177c0a56c18522090342516c9bec8`.

**Observed at the pin.** analyze_construction_contracts calculates incurred over estimated completion, defaults missing estimate to costs incurred, multiplies value by progress, floors recognized profit and provisions absolute expected loss.

**Implementation and preservation contract.** Keep fallback but do not qualify default 100 percent as independent progress evidence, revenue recognition or journal authority.

**Acceptance and floor.** Positive incurred with omitted versus explicit estimate; loss case gets zero recognized profit and positive loss provision candidate.

Design only. Runtime evidence: NotRun. See the [pass summary](../../../../../review/BATCH-096-CALCULATIONS-COVERAGE.md).

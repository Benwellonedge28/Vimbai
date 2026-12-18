# Capital reserves and dividends

Pinned source: [rust/crates/calculations/equity_payroll/src/share_capital.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/calculations/equity_payroll/src/share_capital.rs). Git blob `60fbd26912e985841d64960f3723ef4643617c0d`.

**Observed at the pin.** issue_bonus_shares uses nominal values and unknown reserve fallback; rights_acceptance separates issuance and nominal; interim dividend emits proposed journal.

**Implementation and preservation contract.** Keep existing proposal shapes and negative premium behavior without authorizing share issuance, funds or posting.

**Acceptance and floor.** Unknown reserve uses legacy fallback; discounted rights premium negative; dividend proposed legs kept distinct.

Design only. Runtime evidence: NotRun. See the [pass summary](../../../../../review/BATCH-097-CALCULATIONS-COVERAGE.md).

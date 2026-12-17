# Trial balance and proposed adjustment

Pinned source: [rust/crates/calculations/ratios_statements/src/trial_balance.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/calculations/ratios_statements/src/trial_balance.rs). Git blob `07550b71da04566028ad604d25b71071bc2c6347`.

**Observed at the pin.** generate, validate, classification_summary and adjusted consume JSON. Natural side asset/expense debit and others credit; overdraw opposite column; classification sums displayed columns; first match adjusts.

**Implementation and preservation contract.** Keep corrected sign and duplicate ordering; classification total not net balance or posting proof.

**Acceptance and floor.** Cash500/payables500 Agree; 400 credit+100 debit liability total500; duplicate-name adjustment first only.

Design only. Runtime evidence: NotRun. See the [pass summary](../../../../../review/BATCH-100-CALCULATIONS-COVERAGE.md).

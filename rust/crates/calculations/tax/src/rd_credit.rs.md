# Modeled R&D credit ranking

Pinned source: [rust/crates/calculations/tax/src/rd_credit.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/calculations/tax/src/rd_credit.rs). Git blob `7178b496a86ab0f56967bc33186f7639cfebb743`.

**Observed at the pin.** rd_credit_claim multiplies qualified spend by supplied regular/alternative rates and chooses alternative on tie.

**Implementation and preservation contract.** Keep ranking and wire outputs without inferring verified eligible expenditure or current policy.

**Acceptance and floor.** 100 at .20/.14 yields20 and14; identical rates yield alternative.

Design only. Runtime evidence: NotRun. See the [pass summary](../../../../../review/BATCH-099-CALCULATIONS-COVERAGE.md).

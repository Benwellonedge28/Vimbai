# Grant recognition projection

Pinned source: [rust/crates/calculations/tax_reporting/src/grants.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/calculations/tax_reporting/src/grants.rs). Git blob `7cf8fb16b4e70ecbc6cc64a63aec4ab9b3e9202e`.

**Observed at the pin.** recognize separates asset and income grants, guards zero useful life and returns proposed recognition/journal rows, with default conditions text.

**Implementation and preservation contract.** Preserve model outputs without implying cash, eligibility or actual journal.

**Acceptance and floor.** Asset300 over3 years gives100 each year; income300 annual300 deferred0; zero useful life tested separately.

Design only. Runtime evidence: NotRun. See the [pass summary](../../../../../review/BATCH-099-CALCULATIONS-COVERAGE.md).

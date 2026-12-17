# Exact statement model and health score

Pinned source: [rust/crates/calculations/ratios_statements/src/statements.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/calculations/ratios_statements/src/statements.rs). Git blob `05029f6df182b533871e4a106ae0cc27dac6398d`.

**Observed at the pin.** prepare_statements keeps Money amounts with string JSON and numeric ratios; adapter may default missing current values to1 but explicit zero denominator yields0; score mixes raw and rounded ratios.

**Implementation and preservation contract.** Preserve typed/JSON differences and no issued/audited/ledger assertion from derived view.

**Acceptance and floor.** Equal assets/liabilities123456789012345678902 yield exact equity0; pinned equity string500000 and score93.5; explicit zero ratio0.

Design only. Runtime evidence: NotRun. See the [pass summary](../../../../../review/BATCH-100-CALCULATIONS-COVERAGE.md).

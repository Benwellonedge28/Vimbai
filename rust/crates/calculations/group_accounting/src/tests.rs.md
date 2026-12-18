# Group model fixtures

Pinned source: [rust/crates/calculations/group_accounting/src/tests.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/calculations/group_accounting/src/tests.rs). Git blob `75b7c8ee406bcf48ea5990696075a17716002a5b`.

**Observed at the pin.** Parity tests pin partner losses and zero shares, retirement, goodwill, acquisition/bargain, impairment, pension and caller-source consolidation.

**Implementation and preservation contract.** Preserve intentional different behavior and scope; source test names are not Pass.

**Acceptance and floor.** Execute exact candidate fixtures, retain negative residual and no-loss impairment and separate caller-source branch.

Design only. Runtime evidence: NotRun. See the [pass summary](../../../../../review/BATCH-097-CALCULATIONS-COVERAGE.md).

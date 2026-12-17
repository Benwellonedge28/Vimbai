# R&D credit method comparison

Pinned source: [rust/crates/calculations/tax_reporting/src/credit.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/calculations/tax_reporting/src/credit.rs). Git blob `f8aacbb0ffe35001785d8ae76105c894b473d13a`.

**Observed at the pin.** calculate segregates total and qualifying spend, applies caller rates, preserves category order and favors alternative on tie.

**Implementation and preservation contract.** Keep qualification flags and tie compatibility; not verified eligibility or current policy.

**Acceptance and floor.** 100 qualifying and40 excluded total140; rates15/10 percent give15/10; equal selects alternative.

Design only. Runtime evidence: NotRun. See the [pass summary](../../../../../review/BATCH-099-CALCULATIONS-COVERAGE.md).

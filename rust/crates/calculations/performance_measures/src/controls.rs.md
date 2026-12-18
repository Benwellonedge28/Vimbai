# Control exception scoring

Pinned source: [rust/crates/calculations/performance_measures/src/controls.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/calculations/performance_measures/src/controls.rs). Git blob `9b8b12ca990680945fbcf30bfbac3776e6632fb8`.

**Observed at the pin.** test computes exception rate per Control; zero maps None, up to 5 percent Deficiency, up to 10 percent Significant, above Material; rates rendered as rounded percent. Zero sample has legacy fallback.

**Implementation and preservation contract.** Preserve band inclusivity, stable names and sample-size behavior on existing interface. New qualified audit interface must distinguish no sample from verified absence of exceptions; no assurance opinion.

**Acceptance and floor.** Check 0/20, 1/20, 2/20, 3/20 and zero sample; bands and emitted labels stay distinct.

Design only. Runtime evidence: NotRun. See the [pass summary](../../../../../review/BATCH-096-CALCULATIONS-COVERAGE.md).

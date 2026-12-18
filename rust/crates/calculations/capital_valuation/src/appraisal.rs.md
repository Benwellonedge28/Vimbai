# Project appraisal compatibility

Pinned source: [rust/crates/calculations/capital_valuation/src/appraisal.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/calculations/capital_valuation/src/appraisal.rs). Git blob `21365c448a7e6bb9d12c27b77621dc3d24f4b5f0`.

**Observed at the pin.** project_appraisal scans first integer percent1–100 with nonpositive NPV else zero; payback interpolates but first-year recovery reads1; salvage plus empty flows missing-flow branch.

**Implementation and preservation contract.** Do not conflate integer ladder with solved root or payback with settlement.

**Acceptance and floor.** Investment100 and flow110: ladder10 and legacy first-year payback1; salvage without any flow safe failure.

Design only. Runtime evidence: NotRun. See the [pass summary](../../../../../review/BATCH-100-CALCULATIONS-COVERAGE.md).

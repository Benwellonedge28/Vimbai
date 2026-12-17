# Treasury dashboard model

Pinned source: [rust/crates/calculations/treasury_fx/src/analytics.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/calculations/treasury_fx/src/analytics.rs). Git blob `11b1494f27ce809ada9501f0bf6e975aadfbb163`.

**Observed at the pin.** analyze_treasury uses Common Money, ratio scale10, runway fallback999, assumed yield .05 and FX score capped100.

**Implementation and preservation contract.** Preserve decimal math and label assumptions separately from measured data or financial authority.

**Acceptance and floor.** No-outflow sentinel, FX score cap, and decimal1.75 retention.

Design only. Runtime evidence: NotRun. See the [pass summary](../../../../../review/BATCH-099-CALCULATIONS-COVERAGE.md).

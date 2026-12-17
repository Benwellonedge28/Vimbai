# Legacy corporate tax estimates

Pinned source: [rust/crates/calculations/tax/src/service.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/calculations/tax/src/service.rs). Git blob `5360444b7392a46d5cf56c3d594f00dbdd5da513`.

**Observed at the pin.** calculate uses fixed jurisdiction values and unknown 25 percent fallback; provision annualizes by integer 12 divided by period, with legacy deferred labels.

**Implementation and preservation contract.** Keep fixed assumptions as compatibility only, no current tax or filing claim.

**Acceptance and floor.** Unknown jurisdiction, period1 versus4 factors12 and3, no filing receipt generated.

Design only. Runtime evidence: NotRun. See the [pass summary](../../../../../review/BATCH-099-CALCULATIONS-COVERAGE.md).

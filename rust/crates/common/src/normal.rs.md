# Normal distribution and option model arithmetic

Pinned source: [rust/crates/common/src/normal.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/common/src/normal.rs). Git blob `659c69aa78b9b26481d995fbf38203db360ca914`.

**Observed at the pin.** erf, norm_cdf, norm_pdf, d1_d2 and call/put paths centralize approximate f64 math and legacy helper payload extraction.

**Implementation and preservation contract.** Retain approximation and domain assumptions and distinguish estimate from market observations, pricing advice or execution.

**Acceptance and floor.** CDF symmetry around zero, midpoint0.5, benchmark model fixture under explicit tolerance and invalid-input caller boundary.

Design only. Runtime evidence: NotRun. See the [pass summary](../../../../review/BATCH-098-CALCULATIONS-COVERAGE.md).

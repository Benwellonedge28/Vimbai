# Treasury and covenant estimates

Pinned source: [rust/crates/calculations/advisory/src/treasury.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/calculations/advisory/src/treasury.rs). Git blob `4327f792573bbe241e407941d6f99882761a58d9`.

**Observed at the pin.** Cash pooling models only nonpooled excess over threshold; five fixed covenant checks and emolument calculation with itself as disclosure comparator.

**Implementation and preservation contract.** Preserve current signals and constants; no executed sweep, contractual covenant conclusion or audit proof.

**Acceptance and floor.** Test pooled vs nonpooled, 80 percent and three-account boundary, one breach yields HIGH, five emolument components sum.

Design only. Runtime evidence: NotRun. See the [pass summary](../../../../../review/BATCH-096-CALCULATIONS-COVERAGE.md).

# Tax exposure thresholding

Pinned source: [rust/crates/calculations/tax_reporting/src/risk.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/calculations/tax_reporting/src/risk.rs). Git blob `a5d1662bf61ff8c3e89993a8dad5bf4d5b0e74da`.

**Observed at the pin.** assess sums unweighted/weighted exposures and uses distinct strict bands for individual versus aggregate; dates supplied.

**Implementation and preservation contract.** Keep legacy recommendations without risk assurance or advice.

**Acceptance and floor.** Aggregate25000 and individual10000 remain lower respectively; just above changes bands.

Design only. Runtime evidence: NotRun. See the [pass summary](../../../../../review/BATCH-099-CALCULATIONS-COVERAGE.md).

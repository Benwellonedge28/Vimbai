# XBRL concept presence check

Pinned source: [rust/crates/calculations/tax_reporting/src/xbrl.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/calculations/tax_reporting/src/xbrl.rs). Git blob `515166d5e1e9c22819026608681c3b5b5666d953`.

**Observed at the pin.** generate assembles supplied concepts plus caller stamp, validating required concept presence and error-derived status.

**Implementation and preservation contract.** Retain envelope and limited checks; not actual taxonomy validity, balance, or filing.

**Acceptance and floor.** Omit a required concept and get nonpassing status; caller timestamp retained separately.

Design only. Runtime evidence: NotRun. See the [pass summary](../../../../../review/BATCH-099-CALCULATIONS-COVERAGE.md).

# Tax reporting facade

Pinned source: [rust/crates/calculations/tax_reporting/src/lib.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/calculations/tax_reporting/src/lib.rs). Git blob `6acdb6d3a75ab9407000fffee7f6e7fc5f100df1`.

**Observed at the pin.** Exports seven pure calculator modules for credit, group, VAT, provision, risk, grants and XBRL; dates caller-provided.

**Implementation and preservation contract.** Keep paths and wire conventions; no submission, run-time mounted API or posting inferred.

**Acceptance and floor.** Compile current imports and compare same supplied input/date result without I/O.

Design only. Runtime evidence: NotRun. See the [pass summary](../../../../../review/BATCH-099-CALCULATIONS-COVERAGE.md).

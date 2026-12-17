# VAT recovery estimate

Pinned source: [rust/crates/calculations/tax_reporting/src/vat.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/calculations/tax_reporting/src/vat.rs). Git blob `f3657575a83c2d99f12cfabf636f3b21d87532e6`.

**Observed at the pin.** prepare aggregates supplied sales standard/zero-rated/other treated exempt, tracks standard purchases and splits positive payable and negative refund.

**Implementation and preservation contract.** Preserve compatibility classifications without qualifying exemption/refund or submitting.

**Acceptance and floor.** Output20 input30 yields modeled payable0 refund10; preserve unknown category branch.

Design only. Runtime evidence: NotRun. See the [pass summary](../../../../../review/BATCH-099-CALCULATIONS-COVERAGE.md).

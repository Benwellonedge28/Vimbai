# Legacy tax arithmetic and provision

Pinned source: [rust/crates/calculations/tax/src/corporate.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/calculations/tax/src/corporate.rs). Git blob `0348f37436fc0b96e6edc1434f4f3992ae57789e`.

**Observed at the pin.** calculate_progressive_tax uses brackets; calculate_tax dispatches model by kind; tax_provision distinguishes deferred assets, liabilities and allowance.

**Implementation and preservation contract.** Keep existing default tables, output names and deduction floor. No jurisdictional qualification or posting.

**Acceptance and floor.** Mid-bracket and zero taxable fixtures; isolate allowance reduction of modeled net deferred.

Design only. Runtime evidence: NotRun. See the [pass summary](../../../../../review/BATCH-099-CALCULATIONS-COVERAGE.md).

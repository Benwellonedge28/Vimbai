# Group tax figures

Pinned source: [rust/crates/calculations/tax_reporting/src/group.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/calculations/tax_reporting/src/group.rs). Git blob `f41bde113ba8fb8edd45edd74d3f1a809b783dce`.

**Observed at the pin.** consolidate sums subsidiary income and tax paid, subtracts eliminations; consolidated base and modeled savings are floored.

**Implementation and preservation contract.** Preserve modeled vs paid meaning. No filing or permission to consolidate inferred.

**Acceptance and floor.** Profit100 loss40 elimination10 base50 at20 percent gives10 modeled; unpaid standalone reduces saving separately.

Design only. Runtime evidence: NotRun. See the [pass summary](../../../../../review/BATCH-099-CALCULATIONS-COVERAGE.md).

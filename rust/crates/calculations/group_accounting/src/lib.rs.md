# Group accounting exports

Pinned source: [rust/crates/calculations/group_accounting/src/lib.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/calculations/group_accounting/src/lib.rs). Git blob `a191d4d5b67af3422eff550358d8f05eac8ceb0c`.

**Observed at the pin.** Exports typed consolidation, acquisition, partnership and pension plus JSON wrappers; common helpers reused.

**Implementation and preservation contract.** Keep pure and facade compatibility; no route proof, ownership effect or authorization from export.

**Acceptance and floor.** Compile existing helper imports, compare wrapper output on pinned fixture.

Design only. Runtime evidence: NotRun. See the [pass summary](../../../../../review/BATCH-097-CALCULATIONS-COVERAGE.md).

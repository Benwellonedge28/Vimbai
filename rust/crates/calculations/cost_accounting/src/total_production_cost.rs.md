# Production cost and WIP bridge

Pinned source: [rust/crates/calculations/cost_accounting/src/total_production_cost.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/calculations/cost_accounting/src/total_production_cost.rs). Git blob `77008829cd5f251f1cde24d55f5cf330627f52f2`.

**Observed at the pin.** Adds direct costs and overhead plus opening less closing WIP; unit cost guarded for positive units.

**Implementation and preservation contract.** Preserve signs and output shape; supplied WIP alone not actual inventory or financial posting.

**Acceptance and floor.** Prime35 overhead10 opening8 closing3 gives50; zero unit guard.

Design only. Runtime evidence: NotRun. See the [pass summary](../../../../../review/BATCH-098-CALCULATIONS-COVERAGE.md).

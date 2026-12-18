# Allocation and rationing compatibility

Pinned source: [rust/crates/calculations/capital_valuation/src/allocation.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/calculations/capital_valuation/src/allocation.rs). Git blob `28baafa2a445a273d10d81512f66030e4613015d`.

**Observed at the pin.** tactical_allocation multiplies aggressive weights by105 and others by.95; rationing greedily ranks NPV×.6 plus strategic value×4000 and models IRR via eight-step ladder.

**Implementation and preservation contract.** Preserve anomalous scale and greedy ordering without implying optimal investment or authorization.

**Acceptance and floor.** Weight10 gives1050 versus9.5; limited budget selects top-ranked affordable item, no actual capital allocation.

Design only. Runtime evidence: NotRun. See the [pass summary](../../../../../review/BATCH-100-CALCULATIONS-COVERAGE.md).

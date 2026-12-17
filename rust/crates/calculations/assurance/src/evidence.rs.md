# Evidence flags and thresholds

Pinned source: [rust/crates/calculations/assurance/src/evidence.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/calculations/assurance/src/evidence.rs). Git blob `6a88db757c7ea384acc7f733691bfaf40b26dace`.

**Observed at the pin.** evaluate counts flags over nonempty list, inclusive 70 percent sufficient and 80 percent appropriate. Evidence types keep first-seen order; required types/reliability factors unused.

**Implementation and preservation contract.** Keep outputs and explicitly separate flag aggregation from provenance verification or factor coverage.

**Acceptance and floor.** Ten items with 7 sufficient and 8 appropriate reach thresholds; empty set fails; repeated type appears once in arrival order.

Design only. Runtime evidence: NotRun. See the [pass summary](../../../../../review/BATCH-096-CALCULATIONS-COVERAGE.md).

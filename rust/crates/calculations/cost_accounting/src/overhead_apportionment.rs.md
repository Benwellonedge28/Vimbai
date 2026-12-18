# Basis-weighted apportionment

Pinned source: [rust/crates/calculations/cost_accounting/src/overhead_apportionment.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/calculations/cost_accounting/src/overhead_apportionment.rs). Git blob `16b14e1c85fe0df05ebdd86fb0bebf51386452b1`.

**Observed at the pin.** Sums selected flattened basis, absent value zero; positive total emits every centre including zero-basis rows, all-zero emits none; batch preserves order.

**Implementation and preservation contract.** Preserve actual implementation over contradictory comment. Separate compatibility weighting from exact authoritative allocation.

**Acceptance and floor.** USD100 over3,1,missing yields75,25,0; all-zero no rows; batch period/order retained.

Design only. Runtime evidence: NotRun. See the [pass summary](../../../../../review/BATCH-098-CALCULATIONS-COVERAGE.md).

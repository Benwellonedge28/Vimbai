# Legacy lease estimate and placeholders

Pinned source: [rust/crates/calculations/ifrs/src/lease_management.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/calculations/ifrs/src/lease_management.rs). Git blob `78deda27cdf28e680d18e591bdd06f357d2246e3`.

**Observed at the pin.** calculate discounts inputs, equalizes liability and ROU and splits five buckets evenly; process_payment models 70/30 principal/interest and fixed remaining100000.

**Implementation and preservation contract.** Retain old wire values but do not treat as contractual schedule, payment event or balance.

**Acceptance and floor.** USD1000 outputs700/300, remaining100000; vary payment to show fixed balance; empty schedule branch separate.

Design only. Runtime evidence: NotRun. See the [pass summary](../../../../../review/BATCH-097-CALCULATIONS-COVERAGE.md).

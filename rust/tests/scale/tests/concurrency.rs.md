# Concurrent writers and Book separation tests

Pinned source: [rust/tests/scale/tests/concurrency.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/tests/scale/tests/concurrency.rs). Git blob `6c960b4e772d7368c38017388d0ada24e2b56dc6`.

**Observed at the pin.** Tests 16/100 writers, exact sums, Book isolation, and intact 30-digit amounts under concurrency.

**Implementation and preservation contract.** Keep cardinality, barriers and independent tenant observations; distinguish losslessness from latency/throughput benchmarking.

**Acceptance and floor.** Assert precise expected receipt count and exact aggregate; other Book sees none, and high-digit values survive.

Design only. Runtime evidence: NotRun. See the [pass summary](../../../../review/BATCH-100-CALCULATIONS-COVERAGE.md).

# Greedy throughput constraint estimate

Pinned source: [rust/crates/calculations/cost_accounting/src/throughput.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/calculations/cost_accounting/src/throughput.rs). Git blob `a765a6fd821af69e610091a718ca2e55ec71b3b0`.

**Observed at the pin.** analyze_throughput ranks per constraint minute, allocates eligible demand greedily against capacity and reports contribution, operating expense, profit, ROI/utilization with guards.

**Implementation and preservation contract.** Keep ranking and zero-time behavior; no production-plan or reservation authority.

**Acceptance and floor.** Two products different ranks, limited minutes, idle utilization and zero-time guard.

Design only. Runtime evidence: NotRun. See the [pass summary](../../../../../review/BATCH-098-CALCULATIONS-COVERAGE.md).

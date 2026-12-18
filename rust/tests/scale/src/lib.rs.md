# Shared exact arithmetic and concurrent test helpers

Pinned source: [rust/tests/scale/src/lib.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/tests/scale/src/lib.rs). Git blob `b6df31014443999f95d808e10dfe96ba465b5a90`.

**Observed at the pin.** total sums Common Money; big_amount generates high-digit test values; expense and concurrent_writers set up writer fixtures.

**Implementation and preservation contract.** Maintain pure exact accumulation, bounded fixture concurrency and reusable helpers; test fixture is not evidence of production throughput or posting by itself.

**Acceptance and floor.** Exact large totals; requested number of synthetic writers complete with all outcomes collected; no binary float on amount path.

Design only. Runtime evidence: NotRun. See the [pass summary](../../../../review/BATCH-100-CALCULATIONS-COVERAGE.md).

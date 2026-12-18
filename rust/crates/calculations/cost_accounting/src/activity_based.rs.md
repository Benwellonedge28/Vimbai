# Activity-based cost allocation

Pinned source: [rust/crates/calculations/cost_accounting/src/activity_based.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/calculations/cost_accounting/src/activity_based.rs). Git blob `705c7e4e4279fccaa29410735924970f7fb00a50`.

**Observed at the pin.** calculate_abc divides pool by nonzero driver volume and sums unit/batch/product levels; unit cost uses summed unit drivers.

**Implementation and preservation contract.** Keep levels and denominator guard, no stock consumption or posting.

**Acceptance and floor.** Pinned rates10/100/0 and levels1000/500/500 give total2000 and unit100; zero-driver fixture separately.

Design only. Runtime evidence: NotRun. See the [pass summary](../../../../../review/BATCH-098-CALCULATIONS-COVERAGE.md).

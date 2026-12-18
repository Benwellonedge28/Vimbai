# Job cost and exact settlement arithmetic

Pinned source: [rust/crates/calculations/cost_accounting/src/job_costing.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/calculations/cost_accounting/src/job_costing.rs). Git blob `feacf11e009cc1b13e17f484e06e9bb10bd36eb0`.

**Observed at the pin.** add_cost clones and updates selected component; rollup delegates to settle which derives exact Money profit and zero-contract margin fallback.

**Implementation and preservation contract.** Keep legacy wrappers versus exact path distinct, no persisted job or journal effect.

**Acceptance and floor.** 1000+500+300+200=2000, contract5000 profit3000; zero contract and high precision fractions.

Design only. Runtime evidence: NotRun. See the [pass summary](../../../../../review/BATCH-098-CALCULATIONS-COVERAGE.md).

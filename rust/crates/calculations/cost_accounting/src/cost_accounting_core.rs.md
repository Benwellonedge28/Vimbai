# Job and standard costing model

Pinned source: [rust/crates/calculations/cost_accounting/src/cost_accounting_core.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/calculations/cost_accounting/src/cost_accounting_core.rs). Git blob `6b75b2ac500575b2ff7bd31198b743765f08c5fe`.

**Observed at the pin.** calculate_job_cost adds direct, hours-times-overhead and additional amounts; standard_costing computes actual minus flexed standard by component.

**Implementation and preservation contract.** Preserve per-unit guard and distinct variance convention. No stock, time or journal confirmation.

**Acceptance and floor.** 100 materials+50 labor+20 overhead+30 extras=200, 20/unit at10 units; zero output branch and component120 minus100=20.

Design only. Runtime evidence: NotRun. See the [pass summary](../../../../../review/BATCH-098-CALCULATIONS-COVERAGE.md).

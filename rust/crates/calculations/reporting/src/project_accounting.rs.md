# Project estimates and WIP compatibility

Pinned source: [rust/crates/calculations/reporting/src/project_accounting.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/calculations/reporting/src/project_accounting.rs). Git blob `c126d35a853bb4a07cc2946f08604aa88eb289e7`.

**Observed at the pin.** costs, budget and wip retain legacy labour75 per hour, utilization85.5, contingency labelled remaining, and differing margin/profit bases.

**Implementation and preservation contract.** Retain compatibility labels and exposed values; not actual wage rate, utilization measurement or spending authorization.

**Acceptance and floor.** Vary labour hours and verify fixed rate impact, fixture with no evidence still has legacy utilization display, budget remaining reconciles to modeled contingency.

Design only. Runtime evidence: NotRun. See the [pass summary](../../../../../review/BATCH-097-CALCULATIONS-COVERAGE.md).

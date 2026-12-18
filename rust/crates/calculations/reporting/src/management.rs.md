# Management variance summary

Pinned source: [rust/crates/calculations/reporting/src/management.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/calculations/reporting/src/management.rs). Git blob `d1952773366df64ec3d8c4b1dbb72723612aa1c7`.

**Observed at the pin.** generate_management_report iterates actuals in caller arrival order; two budgets have legacy fallback1; generates performance summary/KPIs.

**Implementation and preservation contract.** Preserve actual ordering and fallback without claiming missing budget was supplied or that report attests accounting state.

**Acceptance and floor.** Reordered actuals preserve consumption order; zero/missing budgets and one negative variance pin shape and denominator behavior.

Design only. Runtime evidence: NotRun. See the [pass summary](../../../../../review/BATCH-097-CALCULATIONS-COVERAGE.md).

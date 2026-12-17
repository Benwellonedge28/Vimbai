# Legacy independent consolidation views

Pinned source: [rust/crates/calculations/group_accounting/src/consolidation_views.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/calculations/group_accounting/src/consolidation_views.rs). Git blob `f696cedf383719864340706fa593e6d91e710d11`.

**Observed at the pin.** JSON breakdowns keep NCI defaults profit500000 equity2500000, fixed acquisition basis and cumulative translation factor1.5.

**Implementation and preservation contract.** Preserve compatibility as explicitly modeled; separate no authoritative group cut, elimination or posting evidence.

**Acceptance and floor.** 20 percent NCI with missing values gives100000/500000 estimates; supplied figures change model, unknown categories remain visible.

Design only. Runtime evidence: NotRun. See the [pass summary](../../../../../review/BATCH-097-CALCULATIONS-COVERAGE.md).

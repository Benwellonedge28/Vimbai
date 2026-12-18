# Caller-scoped centre analysis

Pinned source: [rust/crates/calculations/cost_accounting/src/cost_centre.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/calculations/cost_accounting/src/cost_centre.rs). Git blob `93b48e5f858f92a00c550d65fb061689cbc0306d`.

**Observed at the pin.** create_cost_centre starts requisitions at zero; find_centre searches supplied records; generate_summary separates direct/indirect/overhead and total can include other admitted categories.

**Implementation and preservation contract.** No global registry or actual cost ownership; retain total-vs-subtotal distinction.

**Acceptance and floor.** Pinned direct100 indirect50 overhead30 total205; unknown centre distinct from existing identifier.

Design only. Runtime evidence: NotRun. See the [pass summary](../../../../../review/BATCH-098-CALCULATIONS-COVERAGE.md).

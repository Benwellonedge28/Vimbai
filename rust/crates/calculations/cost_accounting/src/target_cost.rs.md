# Exact decimal target costing

Pinned source: [rust/crates/calculations/cost_accounting/src/target_cost.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/calculations/cost_accounting/src/target_cost.rs). Git blob `fd705e028cb0c1af87e7776fc0288245eaa0a6d1`.

**Observed at the pin.** evaluate emits Money strings; rounds profit and target cost to cents and compares reduction to rounded 30 percent ceiling; preserves ordered components.

**Implementation and preservation contract.** Keep decimal precision and distinguish heuristic feasibility from actual budget authority.

**Acceptance and floor.** Large exact amount beyond f64, zero current cost, ordered component pairs and reconciliation.

Design only. Runtime evidence: NotRun. See the [pass summary](../../../../../review/BATCH-098-CALCULATIONS-COVERAGE.md).

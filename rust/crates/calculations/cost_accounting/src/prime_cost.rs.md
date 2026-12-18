# Prime cost and direct item categories

Pinned source: [rust/crates/calculations/cost_accounting/src/prime_cost.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/calculations/cost_accounting/src/prime_cost.rs). Git blob `c0dd99a0f1d3be843b3b771c0a55d4e460d51ca5`.

**Observed at the pin.** prime_cost sums material labour expense; prime_cost_from_items groups only direct_material, direct_labor and direct_expense.

**Implementation and preservation contract.** Preserve category keys and f64 presentation and guard. No Ledger or Inventory authority.

**Acceptance and floor.** Amounts10/20/5 yield35 and unrelated item excluded; zero unit count case.

Design only. Runtime evidence: NotRun. See the [pass summary](../../../../../review/BATCH-098-CALCULATIONS-COVERAGE.md).

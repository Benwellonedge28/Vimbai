# Marginal costs and contribution

Pinned source: [rust/crates/calculations/cost_accounting/src/marginal.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/calculations/cost_accounting/src/marginal.rs). Git blob `967d36c322e591bde647b51551f0dd465b6516e9`.

**Observed at the pin.** marginal_cost_item sums variable/fixed with positive unit guard; income_statement subtracts variable and fixed; contribution_analysis and forecast_profit use price less variable unit cost.

**Implementation and preservation contract.** Keep breakdown order and percent/denominator convention; no recognized revenue or expense posting.

**Acceptance and floor.** Variable30 fixed10 units3 yields40 and variable/unit10; price10 cost6 units5 fixed8 gives contribution20 profit12.

Design only. Runtime evidence: NotRun. See the [pass summary](../../../../../review/BATCH-098-CALCULATIONS-COVERAGE.md).

# Net realizable and residual estimates

Pinned source: [rust/crates/calculations/performance_measures/src/realizable.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/calculations/performance_measures/src/realizable.rs). Git blob `dbeb1ed9ad9290453089ea6afdf46efea6dd78a1`.

**Observed at the pin.** Provides net_realizable_value, scrap_value, residual_value, inventory_nrv and compare_cost_nrv and JSON adapters using Common Money internally for subtractions.

**Implementation and preservation contract.** Treat estimate as a distinct candidate. Keep current conversion/output and defaults; qualified write-down needs separate evidence, policy and ledger. No market-price claim.

**Acceptance and floor.** 100 proceeds less10 finishing and5 selling gives modeled NRV85; cost90 indicates a 5 shortfall under comparison; no effect.

Design only. Runtime evidence: NotRun. See the [pass summary](../../../../../review/BATCH-096-CALCULATIONS-COVERAGE.md).

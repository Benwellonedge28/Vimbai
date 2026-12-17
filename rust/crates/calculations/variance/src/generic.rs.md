# Budget versus actual sign and rounding

Pinned source: [rust/crates/calculations/variance/src/generic.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/calculations/variance/src/generic.rs). Git blob `4947045ea28f4d6e39b6a6f7aa682d0554b767ca`.

**Observed at the pin.** cost_variance uses budget−actual for Cost, actual−budget for Revenue, with py_round2. revenue_variance separates actual-price at actual quantity and volume at standard price.

**Implementation and preservation contract.** Preserve signs, shared round function and output fields. Cross-consumer corrected semantics require explicit version; no ledger action.

**Acceptance and floor.** Budget100 actual110 yields −10 cost, +10 revenue; AP11 SP10 AQ12 SQ10 gives 12 price and 20 volume.

Design only. Runtime evidence: NotRun. See the [pass summary](../../../../../review/BATCH-096-CALCULATIONS-COVERAGE.md).

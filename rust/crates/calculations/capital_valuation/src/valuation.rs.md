# Exact-money valuation models

Pinned source: [rust/crates/calculations/capital_valuation/src/valuation.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/calculations/capital_valuation/src/valuation.rs). Git blob `04ef39bed1e22525759c609a77e6762c4fb948c4`.

**Observed at the pin.** DCF uses Gordon terminal growth; comparables default10x EV/EBITDA and15x PE, dividend fixed12/5 rates, composite .4/.4/.2 without renormalizing and bounds .85/1.15.

**Implementation and preservation contract.** Preserve model and empty-range behavior without claiming market fair value.

**Acceptance and floor.** Absent comparables defaults, omitted model weights not normalized, empty range zero.

Design only. Runtime evidence: NotRun. See the [pass summary](../../../../../review/BATCH-100-CALCULATIONS-COVERAGE.md).

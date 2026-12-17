# Swap valuation models

Pinned source: [rust/crates/calculations/treasury_fx/src/derivatives.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/calculations/treasury_fx/src/derivatives.rs). Git blob `c58c06fa7b9a1c1e14b57e3e2d351e192ba3a983`.

**Observed at the pin.** value_cross_currency_swaps discounts two notionals using OIS or leg rate fallback, translates leg2; value_swaps fixed PV less floating using frequency periods.

**Implementation and preservation contract.** Retain float modeling and fallback labels; no execution, authoritative position or quote.

**Acceptance and floor.** Compare explicit OIS to blank, frequency branches, and equal fixed/floating modeled zero.

Design only. Runtime evidence: NotRun. See the [pass summary](../../../../../review/BATCH-099-CALCULATIONS-COVERAGE.md).

# Futures, commodity and rate models

Pinned source: [rust/crates/calculations/treasury_fx/src/hedging_analytics.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/calculations/treasury_fx/src/hedging_analytics.rs). Git blob `eb9d37a921e1c4291ad1ecd490865a3fc36045c7`.

**Observed at the pin.** Separate analyzers model future positions, commodity exposure and interest-rate sensitivity; do not share one recommendation threshold.

**Implementation and preservation contract.** Preserve legacy thresholds, modeled probabilities/variance and result shapes; no trade recommendation authority or effect.

**Acceptance and floor.** Position zero-notional guard, commodity volatility boundary and weighted maturity empty/exposure conditions.

Design only. Runtime evidence: NotRun. See the [pass summary](../../../../../review/BATCH-099-CALCULATIONS-COVERAGE.md).

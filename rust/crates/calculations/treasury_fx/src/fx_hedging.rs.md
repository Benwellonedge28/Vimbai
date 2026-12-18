# FX exposures and hedge models

Pinned source: [rust/crates/calculations/treasury_fx/src/fx_hedging.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/calculations/treasury_fx/src/fx_hedging.rs). Git blob `ea6176bfd54c4f609e609d01337ae084e74444be`.

**Observed at the pin.** calculate_fx_hedge uses amount times ratio and fixed .002 charge; analyze_currency_hedge uses fixed conversions and VaR multiplier1.65.

**Implementation and preservation contract.** Preserve scale/placeholder distinctions and no real trading, quote, posting or risk approval.

**Acceptance and floor.** Ratio0/1, known/absent currencies and modeled status branch.

Design only. Runtime evidence: NotRun. See the [pass summary](../../../../../review/BATCH-099-CALCULATIONS-COVERAGE.md).

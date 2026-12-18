# VaR and stress model

Pinned source: [rust/crates/calculations/market_risk/src/var.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/calculations/market_risk/src/var.rs). Git blob `e71e2be975a43f066e804dc3ea93e62505ff11d3`.

**Observed at the pin.** calculate models weighted volatility×.85 and square-root holding days, uses 1.645 and2.326 quantiles and fixed2.063 expected shortfall; stress uses2/3 without horizon scaling.

**Implementation and preservation contract.** Retain explicit approximation and guards; not calibrated capital or exposure assurance.

**Acceptance and floor.** Same exposure at one vs four days doubles modeled VaR but preserves stress; empty portfolio guard.

Design only. Runtime evidence: NotRun. See the [pass summary](../../../../../review/BATCH-099-CALCULATIONS-COVERAGE.md).

# Liquidity projection and stress estimates

Pinned source: [rust/crates/calculations/treasury_fx/src/liquidity.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/calculations/treasury_fx/src/liquidity.rs). Git blob `c4619a27b81ae5e3ae56d01096d4a00ac450396c`.

**Observed at the pin.** forecast_liquidity tracks running cash and floor alerts; analyze_liquidity ratios guard denominators, models facilities and revenue stress using costs.

**Implementation and preservation contract.** Keep legacy stress basis and thresholds while forbidding interpretation as verified available funds or regulatory compliance.

**Acceptance and floor.** Minimum cash boundary, current liabilities zero and two cases with different costs but same revenue.

Design only. Runtime evidence: NotRun. See the [pass summary](../../../../../review/BATCH-099-CALCULATIONS-COVERAGE.md).

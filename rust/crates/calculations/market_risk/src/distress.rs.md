# Distress score heuristic

Pinned source: [rust/crates/calculations/market_risk/src/distress.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/calculations/market_risk/src/distress.rs). Git blob `53b599013f25a102a00080b12e19a1e7ec7357ab`.

**Observed at the pin.** predict sums five weighted ratios with zero guards and manufacturing thresholds2.99/1.81 versus general2.6/1.5.

**Implementation and preservation contract.** Retain strict inequalities; no insolvency finding.

**Acceptance and floor.** Zero assets/liabilities and exact2.99 vs above with manufacturing selected.

Design only. Runtime evidence: NotRun. See the [pass summary](../../../../../review/BATCH-099-CALCULATIONS-COVERAGE.md).

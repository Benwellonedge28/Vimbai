# Typed legacy ratio calculation

Pinned source: [rust/crates/calculations/ratios_statements/src/ratios.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/calculations/ratios_statements/src/ratios.rs). Git blob `8bd9b5e69987b84683bf9163ac6256d2443257ae`.

**Observed at the pin.** calculate_ratios accepts RatioInput with f64 monetary fields and produces liquidity/profitability/leverage/efficiency/valuation and score/recommendations.

**Implementation and preservation contract.** Keep typed DTO, precision and wire shape separate from dynamic ratio_analysis; not external rating or exact Money claim.

**Acceptance and floor.** Pinned current2 quick1.3333 cash.5 WC150000 ROCE14.12 PE15 and no recommendations.

Design only. Runtime evidence: NotRun. See the [pass summary](../../../../../review/BATCH-100-CALCULATIONS-COVERAGE.md).

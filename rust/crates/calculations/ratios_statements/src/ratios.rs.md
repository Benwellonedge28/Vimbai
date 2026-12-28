# Typed legacy ratio calculation

## As built, 2026-12-26

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

Moved on 2026-12-26 to [ratio_analysis.rs](ratio_analysis.rs.md), which has the same ratios, in exact decimals, and answers at `ratio-analysis-ratios`. No address used this file.

Pinned source: [rust/crates/calculations/ratios_statements/src/ratios.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/calculations/ratios_statements/src/ratios.rs). Git blob `8bd9b5e69987b84683bf9163ac6256d2443257ae`.

**Observed at the pin.** calculate_ratios accepts RatioInput with f64 monetary fields and produces liquidity/profitability/leverage/efficiency/valuation and score/recommendations.

**Implementation and preservation contract.** Keep typed DTO, precision and wire shape separate from dynamic ratio_analysis; not external rating or exact Money claim.

**Acceptance and floor.** Pinned current2 quick1.3333 cash.5 WC150000 ROCE14.12 PE15 and no recommendations.

Design only. Runtime evidence: NotRun. See the [pass summary](../../../../../review/BATCH-100-CALCULATIONS-COVERAGE.md).


## Ratios compatibility and qualified results

### Ownership

This file owns the source-backed compatibility requirements and scoped output semantics of ratios. The pinned source anchor is `rust/crates/calculations/ratios_statements/src/ratios.rs`, line 7. Preserve its existing compatibility behavior.

### Does not own

This file does not own other owner state, an external provider operation, Accounting approval, or execution of an investment, purchase, settlement, posting, or filing.

### Invariants

Preserve legacy observations as distinct compatibility behavior. calculate_ratios accepts RatioInput with f64 monetary fields and produces liquidity/profitability/leverage/efficiency/valuation and score/recommendations. A synthetic fallback or incomplete basis must be identifiable and cannot become a qualified externally owned effect.

### Integration

~~~text
Typed synthetic cases with explicit effective cutoff and evidence version
   ↓
Ratios compatibility and qualified results
   ↓
Scoped ratios compatibility harness and independently qualified result reader
~~~

### Scalability

No semantic limit is imposed on valid inputs. Process exact values according to an explicit work budget; surface incomplete scope without hiding rows.

### Determinism

Use versioned input, exact units, deterministic ordering and an explicit legacy-versus-qualified policy. Use the caller-supplied cutoff and preserve exact decimals.

### Resource safety

Use safe Rust and bounded memory. Run only synthetic compatibility fixtures; do not dispatch external orders or modify independently owned records.

### Errors

Keep absent basis, unsupported unit, qualified exact zero and source unavailability distinct; retain the original compatibility outcome.

### Serialization

Keep the existing supported wire shape; qualify scope, owner provenance and exact units independently from the legacy projection.

### Testing

**Proposed; NotRun.** Pin this synthetic compatibility case: Pinned current2 quick1.3333 cash.5 WC150000 ROCE14.12 PE15 and no recommendations. Compare the qualified projection without applying an external effect; preserve any legacy fallback as explicitly unqualified.

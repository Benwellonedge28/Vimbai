# Liquidity projection and stress estimates

Pinned source: [rust/crates/calculations/treasury_fx/src/liquidity.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/calculations/treasury_fx/src/liquidity.rs). Git blob `c4619a27b81ae5e3ae56d01096d4a00ac450396c`.

**Observed at the pin.** forecast_liquidity tracks running cash and floor alerts; analyze_liquidity ratios guard denominators, models facilities and revenue stress using costs.

**Implementation and preservation contract.** Keep legacy stress basis and thresholds while forbidding interpretation as verified available funds or regulatory compliance.

**Acceptance and floor.** Minimum cash boundary, current liabilities zero and two cases with different costs but same revenue.

Design only. Runtime evidence: NotRun. See the [pass summary](../../../../../review/BATCH-099-CALCULATIONS-COVERAGE.md).


## Liquidity compatibility and qualified results

### Ownership

This file owns the source-backed compatibility requirements and scoped output semantics of liquidity. The pinned source anchor is `rust/crates/calculations/treasury_fx/src/liquidity.rs`, line 9. Preserve its existing compatibility behavior.

### Does not own

This file does not own other owner state, an external provider operation, Accounting approval, or execution of an investment, purchase, settlement, posting, or filing.

### Invariants

Preserve legacy observations as distinct compatibility behavior. forecast_liquidity tracks running cash and floor alerts; analyze_liquidity ratios guard denominators, models facilities and revenue stress using costs. A synthetic fallback or incomplete basis must be identifiable and cannot become a qualified externally owned effect.

### Integration

~~~text
Typed synthetic cases with explicit effective cutoff and evidence version
   ↓
Liquidity compatibility and qualified results
   ↓
Scoped liquidity compatibility harness and independently qualified result reader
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

**Proposed; NotRun.** Pin this synthetic compatibility case: Minimum cash boundary, current liabilities zero and two cases with different costs but same revenue. Compare the qualified projection without applying an external effect; preserve any legacy fallback as explicitly unqualified.

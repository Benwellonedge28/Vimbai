# FX exposures and hedge models

Pinned source: [rust/crates/calculations/treasury_fx/src/fx_hedging.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/calculations/treasury_fx/src/fx_hedging.rs). Git blob `ea6176bfd54c4f609e609d01337ae084e74444be`.

**Observed at the pin.** calculate_fx_hedge uses amount times ratio and fixed .002 charge; analyze_currency_hedge uses fixed conversions and VaR multiplier1.65.

**Implementation and preservation contract.** Preserve scale/placeholder distinctions and no real trading, quote, posting or risk approval.

**Acceptance and floor.** Ratio0/1, known/absent currencies and modeled status branch.

Design only. Runtime evidence: NotRun. See the [pass summary](../../../../../review/BATCH-099-CALCULATIONS-COVERAGE.md).


## Calculate fx hedge compatibility boundary

### Ownership

This file owns calculate fx hedge existing compatibility contract and its new synthetic qualification boundary. Retain the compatibility behavior at pinned source line 71.

### Does not own

This file does not own owner mutations, production work, or qualification of missing records.

### Invariants

Preserve the pinned calculate fx hedge behavior and existing return shape. Treat an observed result, an unavailable source and an unqualified partial result as distinct; compatibility does not supply missing owner evidence.

### Integration

~~~text
Exact pinned synthetic scope, cutoff and local test input
   ↓
Calculate fx hedge compatibility boundary
   ↓
Compatibility reader and independent outcome check
~~~

### Scalability

Page bounded fixture data without inventing a semantic domain cap.

### Determinism

Freeze request scope and edition; preserve source ordering during comparisons.

### Resource safety

Use local fixtures and bounded work, with zero external effects.

### Errors

Keep unsupported scope, missing evidence, incomplete coverage and refused input distinct.

### Serialization

Retain pinned response shape and preserve numeric and identity provenance separately.

### Testing

**Proposed; NotRun.** Retain original calculate fx hedge scenario; retry the same mock read under the same explicit edition and compare observed identity. With the original independent source unavailable, do not promote compatibility output to qualified evidence.

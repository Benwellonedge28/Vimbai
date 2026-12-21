# Corporate event models

Pinned source: [rust/crates/calculations/capital_valuation/src/corporate_events.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/calculations/capital_valuation/src/corporate_events.rs). Git blob `8c7ccf52637140b199fbe76b2c7dfa2b6826c558`.

**Observed at the pin.** Uses fixed deal mixes and post-merger bands; synergy discounts months/12 and adds10 percent integration cost; modeled IRR is CAGR; divestiture adds retained value to gain.

**Implementation and preservation contract.** Preserve heuristics and text; no actual terms, sale, journal or approval.

**Acceptance and floor.** Hybrid100 yields60/20/20; zero integration denominator branch and varying retained value.

Design only. Runtime evidence: NotRun. See the [pass summary](../../../../../review/BATCH-100-CALCULATIONS-COVERAGE.md).


## Calculate disposal compatibility boundary

### Ownership

This file owns calculate disposal existing compatibility contract and its new synthetic qualification boundary. Retain the compatibility behavior at pinned source line 258.

### Does not own

This file does not own owner mutations, production work, or qualification of missing records.

### Invariants

Preserve the pinned calculate disposal behavior and existing return shape. Treat an observed result, an unavailable source and an unqualified partial result as distinct; compatibility does not supply missing owner evidence.

### Integration

~~~text
Exact pinned synthetic scope, cutoff and local test input
   ↓
Calculate disposal compatibility boundary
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

**Proposed; NotRun.** Retain original calculate disposal scenario; retry the same mock read under the same explicit edition and compare observed identity. With the original independent source unavailable, do not promote compatibility output to qualified evidence.

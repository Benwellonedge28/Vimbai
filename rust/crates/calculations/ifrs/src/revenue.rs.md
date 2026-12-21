# Contract and relative-price allocation

Pinned source: [rust/crates/calculations/ifrs/src/revenue.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/calculations/ifrs/src/revenue.rs). Git blob `6a8ea2b7a39b2cc8654391686035a8638e478d8c`.

**Observed at the pin.** recognize_revenue links obligations to supplied contract, allocates Money by relative standalone prices and models missing progress zero and collection probability0.95.

**Implementation and preservation contract.** Keep numeric treatment and relationships; supplied progress is not verified fulfilment or posted revenue.

**Acceptance and floor.** Transaction90 with standalone60 and30 allocates60 and30; zero/absent progress not satisfied; use large exact amounts.

Design only. Runtime evidence: NotRun. See the [pass summary](../../../../../review/BATCH-097-CALCULATIONS-COVERAGE.md).


## Calculate ssp allocation compatibility boundary

### Ownership

This file owns calculate ssp allocation existing compatibility contract and its new synthetic qualification boundary. Retain the compatibility behavior at pinned source line 391.

### Does not own

This file does not own owner mutations, production work, or qualification of missing records.

### Invariants

Preserve the pinned calculate ssp allocation behavior and existing return shape. Treat an observed result, an unavailable source and an unqualified partial result as distinct; compatibility does not supply missing owner evidence.

### Integration

~~~text
Exact pinned synthetic scope, cutoff and local test input
   ↓
Calculate ssp allocation compatibility boundary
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

**Proposed; NotRun.** Retain original calculate ssp allocation scenario; retry the same mock read under the same explicit edition and compare observed identity. With the original independent source unavailable, do not promote compatibility output to qualified evidence.

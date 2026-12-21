# Grant measurement modeling

Pinned source: [rust/crates/calculations/ifrs/src/share_based.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/calculations/ifrs/src/share_based.rs). Git blob `62d9b81087b6c0b6a5b4d4bba241368e82ec53af`.

**Observed at the pin.** calculate_share_based_payment distinguishes cash and equity, floors cash intrinsic at zero and guards zero or at/above exercise dilution; fair value calculation floats and rounds.

**Implementation and preservation contract.** Preserve grant and precision boundary, no grant approval, legal obligation or settlement from model.

**Acceptance and floor.** Above-spot exercise yields zero cash intrinsic, at-the-money gives no dilution; pin final cents separately.

Design only. Runtime evidence: NotRun. See the [pass summary](../../../../../review/BATCH-097-CALCULATIONS-COVERAGE.md).


## Calculate share based payment compatibility boundary

### Ownership

This file owns calculate share based payment existing compatibility contract and its new synthetic qualification boundary. Retain the compatibility behavior at pinned source line 138.

### Does not own

This file does not own owner mutations, production work, or qualification of missing records.

### Invariants

Preserve the pinned calculate share based payment behavior and existing return shape. Treat an observed result, an unavailable source and an unqualified partial result as distinct; compatibility does not supply missing owner evidence.

### Integration

~~~text
Exact pinned synthetic scope, cutoff and local test input
   ↓
Calculate share based payment compatibility boundary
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

**Proposed; NotRun.** Retain original calculate share based payment scenario; retry the same mock read under the same explicit edition and compare observed identity. With the original independent source unavailable, do not promote compatibility output to qualified evidence.

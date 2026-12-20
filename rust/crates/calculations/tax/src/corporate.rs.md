# Legacy tax arithmetic and provision

Pinned source: [rust/crates/calculations/tax/src/corporate.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/calculations/tax/src/corporate.rs). Git blob `0348f37436fc0b96e6edc1434f4f3992ae57789e`.

**Observed at the pin.** calculate_progressive_tax uses brackets; calculate_tax dispatches model by kind; tax_provision distinguishes deferred assets, liabilities and allowance.

**Implementation and preservation contract.** Keep existing default tables, output names and deduction floor. No jurisdictional qualification or posting.

**Acceptance and floor.** Mid-bracket and zero taxable fixtures; isolate allowance reduction of modeled net deferred.

Design only. Runtime evidence: NotRun. See the [pass summary](../../../../../review/BATCH-099-CALCULATIONS-COVERAGE.md).


## Calculate progressive tax compatibility boundary

### Ownership

This file owns calculate progressive tax existing compatibility contract and its new synthetic qualification boundary. Retain the compatibility behavior at pinned source line 53.

### Does not own

This file does not own owner mutations, production work, or qualification of missing records.

### Invariants

Preserve the pinned calculate progressive tax behavior and existing return shape. Treat an observed result, an unavailable source and an unqualified partial result as distinct; compatibility does not supply missing owner evidence.

### Integration

~~~text
Exact pinned synthetic scope, cutoff and local test input
   ↓
Calculate progressive tax compatibility boundary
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

**Proposed; NotRun.** Retain original calculate progressive tax scenario; retry the same mock read under the same explicit edition and compare observed identity. With the original independent source unavailable, do not promote compatibility output to qualified evidence.

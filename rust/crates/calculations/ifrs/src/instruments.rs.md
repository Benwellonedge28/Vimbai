# Instrument and modeled loss inputs

Pinned source: [rust/crates/calculations/ifrs/src/instruments.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/calculations/ifrs/src/instruments.rs). Git blob `8e0c5944060062c087e671ad3e16656578d55633`.

**Observed at the pin.** classify_and_measure derives SPPI label from derivative type and business model from category; stage amounts use Common Money and largest modeled amount drives impairment.

**Implementation and preservation contract.** Preserve stage multipliers and labels. Category and fixed fair-value proxy do not verify instrument facts or authorize posting.

**Acceptance and floor.** Carrying100 with stage3 loss-given-default0.40 yields modeled40, leaves60; compare stages and derivative flag.

Design only. Runtime evidence: NotRun. See the [pass summary](../../../../../review/BATCH-097-CALCULATIONS-COVERAGE.md).


## Calculate ecl general compatibility boundary

### Ownership

This file owns calculate ecl general existing compatibility contract and its new synthetic qualification boundary. Retain the compatibility behavior at pinned source line 349.

### Does not own

This file does not own owner mutations, production work, or qualification of missing records.

### Invariants

Preserve the pinned calculate ecl general behavior and existing return shape. Treat an observed result, an unavailable source and an unqualified partial result as distinct; compatibility does not supply missing owner evidence.

### Integration

~~~text
Exact pinned synthetic scope, cutoff and local test input
   ↓
Calculate ecl general compatibility boundary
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

**Proposed; NotRun.** Retain original calculate ecl general scenario; retry the same mock read under the same explicit edition and compare observed identity. With the original independent source unavailable, do not promote compatibility output to qualified evidence.

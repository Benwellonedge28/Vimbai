# Lease measurement and schedule

Pinned source: [rust/crates/calculations/ifrs/src/lease_accounting.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/calculations/ifrs/src/lease_accounting.rs). Git blob `2b66abec32d10f3036e60d81973ece304bf11d5c`.

**Observed at the pin.** calculate_ifrs16 discounts payments/residual and derives ROU after direct costs and incentives; measure_lease_liability rolls interest and principal.

**Implementation and preservation contract.** Preserve period convention, renewal and exemption branches; measurement is not owning, posting or settlement.

**Acceptance and floor.** Two payments100, zero rate/residual gives liability200; costs20 less incentive5 gives ROU215; principal100 each, interest0.

Design only. Runtime evidence: NotRun. See the [pass summary](../../../../../review/BATCH-097-CALCULATIONS-COVERAGE.md).


## Calculate ifrs16 compatibility boundary

### Ownership

This file owns calculate ifrs16 existing compatibility contract and its new synthetic qualification boundary. Retain the compatibility behavior at pinned source line 119.

### Does not own

This file does not own owner mutations, production work, or qualification of missing records.

### Invariants

Preserve the pinned calculate ifrs16 behavior and existing return shape. Treat an observed result, an unavailable source and an unqualified partial result as distinct; compatibility does not supply missing owner evidence.

### Integration

~~~text
Exact pinned synthetic scope, cutoff and local test input
   ↓
Calculate ifrs16 compatibility boundary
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

**Proposed; NotRun.** Retain original calculate ifrs16 scenario; retry the same mock read under the same explicit edition and compare observed identity. With the original independent source unavailable, do not promote compatibility output to qualified evidence.

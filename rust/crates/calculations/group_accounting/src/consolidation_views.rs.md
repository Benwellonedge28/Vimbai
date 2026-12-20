# Legacy independent consolidation views

Pinned source: [rust/crates/calculations/group_accounting/src/consolidation_views.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/calculations/group_accounting/src/consolidation_views.rs). Git blob `f696cedf383719864340706fa593e6d91e710d11`.

**Observed at the pin.** JSON breakdowns keep NCI defaults profit500000 equity2500000, fixed acquisition basis and cumulative translation factor1.5.

**Implementation and preservation contract.** Preserve compatibility as explicitly modeled; separate no authoritative group cut, elimination or posting evidence.

**Acceptance and floor.** 20 percent NCI with missing values gives100000/500000 estimates; supplied figures change model, unknown categories remain visible.

Design only. Runtime evidence: NotRun. See the [pass summary](../../../../../review/BATCH-097-CALCULATIONS-COVERAGE.md).


## Validate from json compatibility boundary

### Ownership

This file owns validate from json existing compatibility contract and its new synthetic qualification boundary. Retain the compatibility behavior at pinned source line 297.

### Does not own

This file does not own owner mutations, production work, or qualification of missing records.

### Invariants

Preserve the pinned validate from json behavior and existing return shape. Treat an observed result, an unavailable source and an unqualified partial result as distinct; compatibility does not supply missing owner evidence.

### Integration

~~~text
Exact pinned synthetic scope, cutoff and local test input
   ↓
Validate from json compatibility boundary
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

**Proposed; NotRun.** Run the original validate from json compatibility test at cutoff A and stage a changed fixture version B. The original known result remains at A; report any missing qualification in B independently.

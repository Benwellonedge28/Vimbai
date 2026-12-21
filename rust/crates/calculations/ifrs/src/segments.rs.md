# Segment threshold estimates

Pinned source: [rust/crates/calculations/ifrs/src/segments.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/calculations/ifrs/src/segments.rs). Git blob `cc6160b0b0c092810d3e26cfb75b457c64f3bb1f`.

**Observed at the pin.** report_segments tests inclusive 10 percent revenue/absolute profit relative to net total/asset and reconciles supplied rows.

**Implementation and preservation contract.** Preserve denominator and guard semantics without classifying customer reporting obligations from calculation alone.

**Acceptance and floor.** Exactly10 versus below; test losing segment numerator and offset profit/loss/empty list.

Design only. Runtime evidence: NotRun. See the [pass summary](../../../../../review/BATCH-097-CALCULATIONS-COVERAGE.md).


## Report segments compatibility boundary

### Ownership

This file owns report segments existing compatibility contract and its new synthetic qualification boundary. Retain the compatibility behavior at pinned source line 95.

### Does not own

This file does not own owner mutations, production work, or qualification of missing records.

### Invariants

Preserve the pinned report segments behavior and existing return shape. Treat an observed result, an unavailable source and an unqualified partial result as distinct; compatibility does not supply missing owner evidence.

### Integration

~~~text
Exact pinned synthetic scope, cutoff and local test input
   ↓
Report segments compatibility boundary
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

**Proposed; NotRun.** Keep the existing report segments fixture at a fixed scope, then remove one required mocked source from an otherwise matching result. Verify incomplete scope is labelled and does not become a completed empty result.

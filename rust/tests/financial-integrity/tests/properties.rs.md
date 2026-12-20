# Seeded double-entry properties

Pinned source: [rust/tests/financial-integrity/tests/properties.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/tests/financial-integrity/tests/properties.rs). Git blob `f436571a50666b7455dbf7645d4b60b69bc5ce68`.

**Observed at the pin.** Local xorshift generator creates Money movements; tests balanced and mirrored entries, every generated imbalance and float/exact door boundaries.

**Implementation and preservation contract.** Retain machine-independent seeded reproducibility and explicit no-plug mirrored control. Sampled tests not a formal proof of all adapters.

**Acceptance and floor.** Replay failing seed; test huge exact amount, deliberately imbalanced movement and documented float boundary.

Design only. Runtime evidence: NotRun. See the [pass summary](../../../../review/BATCH-097-CALCULATIONS-COVERAGE.md).


## Properties compatibility fixture

### Ownership

This file owns the existing properties compatibility assertion and a distinct qualification contrast. Retain the existing compatibility behavior at pinned source line 101.

### Does not own

This file does not own production service behavior, source-of-truth writes, or deployment approval.

### Invariants

The existing scoped fixture expresses this compatibility expectation: “random entries balance once double entry is applied.” Keep its native expected shape and comparison baseline separate from any new qualified owner result.

### Integration

~~~text
Pinned synthetic fixture with explicit owner evidence status
   ↓
Properties compatibility fixture
   ↓
Compatibility assertion and readiness review
~~~

### Scalability

No product limit is inferred from fixture size. Isolate the cases and report incomplete setup.

### Determinism

Freeze original fixture input, scope, expected shape and cutoff; schedule does not change comparison.

### Resource safety

Use isolated mock or local fixture data, bound I/O and do not execute provider effects.

### Errors

Distinguish incompatible fixture, missing owner data, comparison failure and NotRun.

### Serialization

Retain source fixture field identity and existing wire shape; no new production wire contract.

### Testing

**Proposed; NotRun.** Retain the original “random entries balance once double entry is applied” case. Repeat the same pinned fixture against the compatible reader with an unavailable independent source; do not conflate a compatible response shape with qualified data completeness.

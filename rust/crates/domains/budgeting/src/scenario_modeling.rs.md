# scenario_modeling.rs design contract

**Contract:** TRUST7-068 · **Owner lane:** Consumer-facing adapters and domains · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/budgeting/src/scenario_modeling.rs). Pinned path verified. Not a full source, call-site, profile, or runtime review.

## Owned behavior

Generate versioned what-if result with explicit inputs and dependency bounds only, never journal impact.

## Boundary and compatibility

The named service owns its own evidence and orchestration only; no new payment custody, permission, or ledger authority. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

ScenarioDependencyUnknown prevents qualified compare. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST7-068-A1

Changing input assumption produces new estimate, not an actual posting. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


## Scenario outputs separate modeled point and qualified uncertainty

### Ownership

This file owns what-if scenario graph and explicit projection coverage.

### Does not own

This file does not own base forecast approval, accounting posting, or arbitrary real-world confidence bounds.

### Invariants

Legacy what_if produces scenario results for configured rules; qualified graph resolves dependencies and refuses cyclic evaluation before producing values. Point output without qualified distribution remains point-only. Comparison must pin basis and inputs so changes in assumptions create a new version rather than revise a published baseline.

### Integration

~~~text
Versioned scenario graph and approved forecast inputs
   ↓
Scenario outputs separate modeled point and qualified uncertainty
   ↓
Budget comparison and management review
~~~

### Scalability

Validate graph and paginate exhaustive dependency evidence before evaluation.

### Determinism

Freeze graph, ordering, forecast cut and uncertainty method; no fabricated intervals.

### Resource safety

Keep projections non-operative and reject incompatible input units before running.

### Errors

ScenarioCycle, IntervalUnavailable, BasisMismatch.

### Serialization

Scenario/edition, input references, exact point, optional interval and coverage reason.

### Testing

**Proposed; NotRun.** USD 100 point without interval evidence stays point-only. A cycle yields no calculated scenario and cannot change an approved budget.

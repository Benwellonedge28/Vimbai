# revaluation.rs design contract

**Contract:** TRUST8-048 · **Owner lane:** Assets · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/assets/src/revaluation.rs). Pinned path verified. Not a full source, call-site, profile, or runtime review.

## Owned behavior

Consume verified valuation and policy edition at exact scope and date; propose movement against prior owner-approved baseline.

## Boundary and compatibility

Assets owns the scoped asset register and lifecycle observations; Accounting owns interpretation, and Ledger authority confirms postings. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

AssetRevaluationBasisConflict preserves previous valuation evidence. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST8-048-A1

Concurrent valuation accepted first fences stale proposed journal. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


## Reconciled implementation contract: Valuation evidence cannot be inferred from original cost

### Ownership

This file owns Valuation evidence cannot be inferred from original cost as an exact, scoped administrative record.

### Does not own

This file does not own Ledger posting, external actions, ownership change or live authority.

### Invariants

Legacy missing fair value falls back to original cost. Retain compatibility display, but qualified revaluation requires one exact valuation per asset and Book; wrong-asset equal amount does not qualify or use another asset reserve.

### Integration

~~~text
Assets owner evidence
   ↓
Valuation evidence cannot be inferred from original cost
   ↓
Valuation evidence cannot be inferred from original cost consumer with a pinned Book scope
~~~

### Scalability

Admit bounded source rows and exact-unit work before processing; keep explicit incomplete coverage

### Determinism

Pin scope, policy version and source ordering; original source IDs survive replay

### Resource safety

Use checked arithmetic and cancellation without partial qualified publication

### Errors

Missing or mismatched evidence yields a typed unresolved state without downstream business effects

### Serialization

Version amount, currency, unit, snapshot and provenance separately from compatibility presentation

### Testing

**Proposed; NotRun.** Asset cost USD100 and carrying USD70 with absent valuation can display USD100 as legacy estimate, but qualified state is MissingValuation. Same USD100 from another asset also fails.

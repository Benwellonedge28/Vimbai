# goodwill.rs design contract

**Contract:** TRUST8-042 · **Owner lane:** Assets · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/assets/src/goodwill.rs). Pinned path verified. Not a full source, call-site, profile, or runtime review.

## Owned behavior

Bind approved purchase allocation and impairment evidence at qualified dates; keep Goodwill ownership and accounting proposal distinct.

## Boundary and compatibility

Assets owns the scoped asset register and lifecycle observations; Accounting owns interpretation, and Ledger authority confirms postings. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

GoodwillAllocationUnreviewed prevents recognized proposal. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST8-042-A1

One allocation input stale: no financial posting and draft remains. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


## Reconciled implementation contract: Goodwill recoverability comparison evidence

### Ownership

This file owns Goodwill recoverability comparison evidence as an exact, scoped administrative record.

### Does not own

This file does not own Ledger posting, external actions, ownership change or live authority.

### Invariants

Pinned TestMethod selects fair-value-only or higher of fair value and value in use. Preserve method and same-scope evidence, rejecting incomparable projections before producing an administrative impairment candidate.

### Integration

~~~text
Assets owner evidence
   ↓
Goodwill recoverability comparison evidence
   ↓
Goodwill recoverability comparison evidence consumer with a pinned Book scope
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

**Proposed; NotRun.** Carrying USD100, fair USD70, use USD85 gives candidate USD15 under higher-of and USD30 under fair only. Missing evidence for higher-of must not silently reduce to fair-only.

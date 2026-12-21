# lib.rs design contract

**Contract:** TRUST10-029 · **Owner lane:** Consumer-facing adapters and domains · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/compliance/src/lib.rs). Pinned path verified. Not a full source, call-site, profile, or runtime review.

## Owned behavior

Route exact scope to qualified assessment profile; no regulatory filing, clearance or enforcement.

## Boundary and compatibility

The named service owns its own evidence and orchestration only; no new payment custody, permission, or ledger authority. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

ComplianceProfileUnavailable cannot select neighboring profile. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST10-029-A1

Unsupported request produces no affirmative disposition or mutation. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


## Reconciled implementation contract: Separate configured controls and observed operating evidence across exposed modules

### Ownership

This file owns consumer evidence boundaries for current compliance module exports.

### Does not own

This file does not own legal certification, provider execution, access grants and accounting or control actuation.

### Invariants

Pinned crate root exposes four Book-scoped services: sox, risks, regulation and privacy. A consumer may read configuration and scoped observations from the appropriate service but may not use a response from the regulation or risks view as a qualifying independent operating test. Module exposure is not an execution result.

### Integration

~~~text
Scoped synthetic control design reference, qualified operation sample and original evidence cut
   ↓
Separate configured controls and observed operating evidence across exposed modules
   ↓
Authorized compliance report reviewer
~~~

### Scalability

Use bounded reads at one Book evidence cutoff and explicit operating coverage status.

### Determinism

Separate source module and evidence revision before making comparisons.

### Resource safety

No grants or control effects by querying listed modules; unauthorized source rows are hidden.

### Errors

MissingOperationalEvidence remains NotRun and does not affect design qualification.

### Serialization

Versioned Book scope, source module, design status and independent operating outcome state.

### Testing

**Proposed; NotRun.** Rev176 L: qualified design and zero sampled operations returns operating NotRun. Check a successful read of a separate regulations dashboard does not become a control execution result or qualify pass.

# internal_rate_return.rs design contract

**Contract:** TRUST9-051 · **Owner lane:** Consumer-facing adapters and domains · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/finance/src/internal_rate_return.rs). Pinned path verified. Not a full source, call-site, profile, or runtime review.

## Owned behavior

Use qualified Calculation profile and preserve ambiguity across roots, no default solution.

## Boundary and compatibility

The named service owns its own evidence and orchestration only; no new payment custody, permission, or ledger authority. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

IrrRootsAmbiguous withholds unique recommendation. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST9-051-A1

Two qualified roots from nonconventional synthetic flows both reported as ambiguous. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


## Reconciled implementation contract: Internal rate return

### Ownership

This file owns Internal rate return evidence projection and qualification only.

### Does not own

This file does not own Financing execution, trades, movement, legal rulings, external submission, access grants, or changing independent sources.

### Invariants

Historical numeric output is distinct from independently qualified scenario result; require timed comparable flows and method edition, report ambiguous roots or missing method evidence rather than pick.

### Integration

~~~text
Scoped plan and qualified source assumptions
   ↓
Internal rate return
   ↓
Authorized evidence, historical review, reconciliation and advisory consumers
~~~

### Scalability

Page by stable scoped original keys and a qualified cutoff; expose incomplete coverage independent of measure.

### Determinism

Keep original identities, evidence roles, owner revisions, exact quantities and effective/recorded scope distinct.

### Resource safety

Safe Rust only; use bounded work and retained evidence; honor cancellation without any inferred business effects.

### Errors

ScopeMismatch, EvidenceIncomplete, VersionConflict, UnsupportedEdition or NotEvaluated.

### Serialization

Serialize versioned source references, scope and exact typed units; unknown, withheld, zero and unusable remain distinguishable.

### Testing

**Proposed; NotRun.** Two cases share a projected net value but only one includes full costs; the incomplete case stays provisional and is not ranked as equivalent. Additional module case: Replay unchanged calculate_bisection response at original scoped cut and compare strengthened qualification independently. Hold result numerically equal while removing one original cost, source or method basis; reject equivalent qualification. Expected: Historical numeric output is distinct from independently qualified scenario result; require timed comparable flows and method edition, report ambiguous roots or missing method evidence rather than pick.

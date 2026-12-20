# helpers.rs design contract

**Contract:** TRUST9-102 · **Owner lane:** Consumer-facing adapters and domains · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/treasury/src/helpers.rs). Pinned path verified. Not a full source, call-site, profile, or runtime review.

## Owned behavior

Centralize scope and compatible-unit checks only; use existing shared exact definitions and maths.

## Boundary and compatibility

The named service owns its own evidence and orchestration only; no new payment custody, permission, or ledger authority. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

TreasuryUnitsMismatch refuses unqualified mixed-currency totals. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST9-102-A1

Two different currencies do not aggregate using displayed values. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


## Reconciled implementation contract: Helpers

### Ownership

This file owns Helpers evidence projection and qualification only.

### Does not own

This file does not own Financing execution, trades, movement, legal rulings, external submission, access grants, or changing independent sources.

### Invariants

Preserve legacy binary number parsing in compatibility-only views; exact Money must retain its typed denomination and precision in qualified Treasury evidence, with unsupported precision handling explicit.

### Integration

~~~text
Qualified cash/risk observations and dated assumptions
   ↓
Helpers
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

**Proposed; NotRun.** USD 100 plus EUR 100 remain separate unless the intended view has a qualified rate of 1.20 USD/EUR; then USD 220 is a view only, not a conversion or hedge. Additional module case: Replay unchanged pub(crate) fn number behavior or export at original scoped cut and compare strengthened qualification independently. Retain distinct USD and EUR originals after removing the approved view-rate evidence. Expected: Preserve legacy binary number parsing in compatibility-only views; exact Money must retain its typed denomination and precision in qualified Treasury evidence, with unsupported precision handling explicit.

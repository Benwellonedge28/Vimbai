# lib.rs design contract

**Contract:** TRUST9-103 · **Owner lane:** Consumer-facing adapters and domains · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/treasury/src/lib.rs). Pinned path verified. Not a full source, call-site, profile, or runtime review.

## Owned behavior

Coordinate scoped Treasury proposal and read APIs, independent approval and effect owner receipts.

## Boundary and compatibility

The named service owns its own evidence and orchestration only; no new payment custody, permission, or ledger authority. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

TreasuryOperationUnauthorized refuses implicit external execution. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST9-103-A1

Report reader cannot transfer from a Treasury view. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


## Reconciled implementation contract: Lib

### Ownership

This file owns Lib evidence projection and qualification only.

### Does not own

This file does not own Financing execution, trades, movement, legal rulings, external submission, access grants, or changing independent sources.

### Invariants

Existing public module exports remain stable. Display booked, verified available, restricted, and expected balances as materially different roles; module presence cannot prove authorized banking activity.

### Integration

~~~text
Qualified cash/risk observations and dated assumptions
   ↓
Lib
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

**Proposed; NotRun.** USD 100 available, EUR 100 restricted and USD 50 expected remain distinct. A pooled total or an internal status marked completed cannot report funds transferred or available. Additional module case: Replay unchanged pub mod cash_management behavior or export at original scoped cut and compare strengthened qualification independently. Retain verified USD100, restricted EUR100 and expected USD50 in separate roles. Expected: Existing public module exports remain stable. Display booked, verified available, restricted, and expected balances as materially different roles; module presence cannot prove authorized banking activity.

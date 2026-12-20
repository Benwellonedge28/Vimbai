# treasury_compliance.rs design contract

**Contract:** TRUST9-107 · **Owner lane:** Consumer-facing adapters and domains · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/treasury/src/treasury_compliance.rs). Pinned path verified. Not a full source, call-site, profile, or runtime review.

## Owned behavior

Evaluate versioned approved controls against scoped evidence and keep unassessed independent from legal conclusions.

## Boundary and compatibility

The named service owns its own evidence and orchestration only; no new payment custody, permission, or ledger authority. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

TreasuryControlEvidenceMissing does not pass. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST9-107-A1

Missing approval results in exception or unassessed under admitted config. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


## Reconciled implementation contract: Treasury compliance

### Ownership

This file owns Treasury compliance evidence projection and qualification only.

### Does not own

This file does not own Financing execution, trades, movement, legal rulings, external submission, access grants, or changing independent sources.

### Invariants

Show original scoped check status and source editions only; no compliance determination or certification from a successful read.

### Integration

~~~text
Qualified cash/risk observations and dated assumptions
   ↓
Treasury compliance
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

**Proposed; NotRun.** A position view with one unverified bank balance shows partial coverage. The report remains incomplete and cannot trigger movement or be counted as available liquidity. Additional module case: Replay unchanged list_checks response at original scoped cut and compare strengthened qualification independently. Remove one coverage source and report incomplete status rather than qualified zero. Expected: Show original scoped check status and source editions only; no compliance determination or certification from a successful read.

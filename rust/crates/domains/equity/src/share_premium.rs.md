# share_premium.rs design contract

**Contract:** TRUST8-078 · **Owner lane:** Equity · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/equity/src/share_premium.rs). Pinned path verified. Not a full source, call-site, profile, or runtime review.

## Owned behavior

Calculate/propose exact attributable premium based on approved issued units and nominal basis; distinguish presentation and ledger outcome.

## Boundary and compatibility

Equity owns holding and corporate action facts. It cannot issue tenancy membership, legal permission or financial settlement proofs. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

SharePremiumBasisMismatch blocks mixed class basis. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST8-078-A1

Two classes using different nominal amounts cannot apply one average without explicit allocation. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


## Reconciled implementation contract: Share premium

### Ownership

This file owns Share premium evidence projection and qualification only.

### Does not own

This file does not own Financing execution, trades, movement, legal rulings, external submission, access grants, or changing independent sources.

### Invariants

Separate observed premium computation from committed accounting posting. Preserve source scope and independently confirmed incoming amount, keeping old display response.

### Integration

~~~text
Scope-qualified share facts, register revisions and independent receipt evidence
   ↓
Share premium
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

**Proposed; NotRun.** A dividend declaration appears in an approved report, but the posting receipt is unresolved. The report must not label it posted or settled. Additional module case: Replay unchanged premium_summary response at original scoped cut and compare strengthened qualification independently. Keep report generation separate from settlement and accounting evidence. Expected: Separate observed premium computation from committed accounting posting. Preserve source scope and independently confirmed incoming amount, keeping old display response.

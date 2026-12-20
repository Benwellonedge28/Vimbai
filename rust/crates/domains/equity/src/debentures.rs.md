# debentures.rs design contract

**Contract:** TRUST8-068 · **Owner lane:** Equity · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/equity/src/debentures.rs). Pinned path verified. Not a full source, call-site, profile, or runtime review.

## Owned behavior

Track scoped instrument, authorized terms and ownership evidence independently from liability/financial effects.

## Boundary and compatibility

Equity owns holding and corporate action facts. It cannot issue tenancy membership, legal permission or financial settlement proofs. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

DebentureTermsUnqualified prevents recognized schedule or proposal. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST8-068-A1

Amend coupon after review: old schedule remains historical, new effect needs qualified terms. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


## Reconciled implementation contract: Debentures

### Ownership

This file owns Debentures evidence projection and qualification only.

### Does not own

This file does not own Financing execution, trades, movement, legal rulings, external submission, access grants, or changing independent sources.

### Invariants

Keep accrued, externally observed payment and independent journal result separate; listing a historic interest entry does not imply settlement or alter securities.

### Integration

~~~text
Scope-qualified share facts, register revisions and independent receipt evidence
   ↓
Debentures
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

**Proposed; NotRun.** A dividend declaration appears in an approved report, but the posting receipt is unresolved. The report must not label it posted or settled. Additional module case: Replay unchanged list_interest response at original scoped cut and compare strengthened qualification independently. Keep report generation separate from settlement and accounting evidence. Expected: Keep accrued, externally observed payment and independent journal result separate; listing a historic interest entry does not imply settlement or alter securities.

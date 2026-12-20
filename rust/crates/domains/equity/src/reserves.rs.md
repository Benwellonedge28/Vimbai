# reserves.rs design contract

**Contract:** TRUST8-074 · **Owner lane:** Equity · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/equity/src/reserves.rs). Pinned path verified. Not a full source, call-site, profile, or runtime review.

## Owned behavior

Classify exact reserve scope and approved effective transfer policy; separate interim plan and confirmed journal facts.

## Boundary and compatibility

Equity owns holding and corporate action facts. It cannot issue tenancy membership, legal permission or financial settlement proofs. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

EquityReservePolicyConflict blocks unapproved transfer. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST8-074-A1

Restricted-to-unrestricted plan without release proof yields no committed-equity effect. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


## Reconciled implementation contract: Reserves

### Ownership

This file owns Reserves evidence projection and qualification only.

### Does not own

This file does not own Financing execution, trades, movement, legal rulings, external submission, access grants, or changing independent sources.

### Invariants

Read original reserve category, posting evidence and caller scope at the requested cut; approval or a reserve delta alone does not certify payment.

### Integration

~~~text
Scope-qualified share facts, register revisions and independent receipt evidence
   ↓
Reserves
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

**Proposed; NotRun.** A dividend declaration appears in an approved report, but the posting receipt is unresolved. The report must not label it posted or settled. Additional module case: Replay unchanged reserve_history response at original scoped cut and compare strengthened qualification independently. Keep report generation separate from settlement and accounting evidence. Expected: Read original reserve category, posting evidence and caller scope at the requested cut; approval or a reserve delta alone does not certify payment.

# initial_investment.rs design contract

**Contract:** TRUST8-070 · **Owner lane:** Equity · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/equity/src/initial_investment.rs). Pinned path verified. Not a full source, call-site, profile, or runtime review.

## Owned behavior

Bind contributor, approved amount/unit, source facts and durable initial contribution identity; Accounting classifies proposal and posting owner confirms.

## Boundary and compatibility

Equity owns holding and corporate action facts. It cannot issue tenancy membership, legal permission or financial settlement proofs. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

InitialInvestmentIdentityConflict refuses changed amount at same key. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST8-070-A1

Repeat accepted intent then alter currency; one receipt and conflict. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


## Reconciled implementation contract: Initial investment

### Ownership

This file owns Initial investment evidence projection and qualification only.

### Does not own

This file does not own Financing execution, trades, movement, legal rulings, external submission, access grants, or changing independent sources.

### Invariants

Preserve sourced investment outlay evidence and exact amount roles; a stored nominal paid label does not replace observed receipt.

### Integration

~~~text
Scope-qualified share facts, register revisions and independent receipt evidence
   ↓
Initial investment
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

**Proposed; NotRun.** Legacy paid status for USD100 with USD60 verified leaves USD40 unsettled; no separate posting is inferred from a journal-text field. Additional module case: Replay unchanged list_investments response at original scoped cut and compare strengthened qualification independently. Legacy paid100 alone cannot hide the actual verified60 and open40. Expected: Preserve sourced investment outlay evidence and exact amount roles; a stored nominal paid label does not replace observed receipt.

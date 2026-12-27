# insurance_claims.rs design contract

## As built, 2026-12-27

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

The part of a claim that is covered is exact, as text with four places, and null when nothing was claimed.

**Contract:** TRUST9-050 · **Owner lane:** Consumer-facing adapters and domains · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/finance/src/insurance_claims.rs). Pinned path verified. Not a full source, call-site, profile, or runtime review.

## Owned behavior

Track observed insurer outcome, estimate, accepted liability and actual settlement separately; Finance does not pay claims.

## Boundary and compatibility

The named service owns its own evidence and orchestration only; no new payment custody, permission, or ledger authority. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

ClaimSettlementEvidenceMissing prevents paid status. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST9-050-A1

Proposed amount without trusted settlement remains estimated. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


## Reconciled implementation contract: Insurance claims

### Ownership

This file owns Insurance claims evidence projection and qualification only.

### Does not own

This file does not own Financing execution, trades, movement, legal rulings, external submission, access grants, or changing independent sources.

### Invariants

Legacy list markers such as processed describe local status only; independently verified claim proceeds stay separate from source record without sending or processing claims.

### Integration

~~~text
Scoped plan and qualified source assumptions
   ↓
Insurance claims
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

**Proposed; NotRun.** A trade-finance record carries a legacy paid label but no matched bank receipt. Show settlement unverified and leave owner balance unchanged. Additional module case: Replay unchanged claims response at original scoped cut and compare strengthened qualification independently. Replace bank proof with a legacy paid label; keep outcome unverified. Expected: Legacy list markers such as processed describe local status only; independently verified claim proceeds stay separate from source record without sending or processing claims.

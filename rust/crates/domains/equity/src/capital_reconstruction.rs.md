# capital_reconstruction.rs design contract

## As built, 2026-12-26

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

Changing the capital of a company.

| Rule | Where it is tested |
| --- | --- |
| The summary adds up every reconstruction | Not tested in this file; the reading itself is tested in the database part |

**Contract:** TRUST8-067 · **Owner lane:** Equity · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/equity/src/capital_reconstruction.rs). Pinned path verified. Not a full source, call-site, profile, or runtime review.

## Owned behavior

Bind effective date, entity, exact capital classes and approved corporate decision; prepare attributed Accounting proposal, no direct ledger posting.

## Boundary and compatibility

Equity owns holding and corporate action facts. It cannot issue tenancy membership, legal permission or financial settlement proofs. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

CapitalReconstructionPlanStale blocks publish. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST8-067-A1

Advance class revision after approval; stale conversion cannot replace register. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


## Reconciled implementation contract: Capital reconstruction

### Ownership

This file owns Capital reconstruction evidence projection and qualification only.

### Does not own

This file does not own Financing execution, trades, movement, legal rulings, external submission, access grants, or changing independent sources.

### Invariants

Preserve historical arithmetic separately from qualified register migration; a synthetic reduction yielding unchanged totals still fails if holder/class associations differ.

### Integration

~~~text
Scope-qualified share facts, register revisions and independent receipt evidence
   ↓
Capital reconstruction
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

**Proposed; NotRun.** Two share registers total the same units with different holder assignments. Block cutover and retain history unchanged until reconciled. Additional module case: Replay unchanged reduction response at original scoped cut and compare strengthened qualification independently. Swap equal holdings between scoped holders and reject migration. Expected: Preserve historical arithmetic separately from qualified register migration; a synthetic reduction yielding unchanged totals still fails if holder/class associations differ.

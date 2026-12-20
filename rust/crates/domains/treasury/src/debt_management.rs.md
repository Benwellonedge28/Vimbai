# debt_management.rs design contract

**Contract:** TRUST9-100 · **Owner lane:** Consumer-facing adapters and domains · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/treasury/src/debt_management.rs). Pinned path verified. Not a full source, call-site, profile, or runtime review.

## Owned behavior

Consume qualified contract/schedule revisions, separate modeled versus settled obligations, no independent liabilities authority.

## Boundary and compatibility

The named service owns its own evidence and orchestration only; no new payment custody, permission, or ledger authority. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

DebtScheduleRevisionStale leaves historical view unchanged. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST9-100-A1

New approved schedule fences older projection from being current. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


## Reconciled implementation contract: Debt management

### Ownership

This file owns Debt management evidence projection and qualification only.

### Does not own

This file does not own Financing execution, trades, movement, legal rulings, external submission, access grants, or changing independent sources.

### Invariants

Read exact original observed liability edition, maturity window and current-currency roles; later refinancing proposals do not rewrite prior fiscal reads.

### Integration

~~~text
Qualified cash/risk observations and dated assumptions
   ↓
Debt management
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

**Proposed; NotRun.** Fiscal-year F2 input must not overwrite the F1 original for the same sovereign entity. Two USD 100 balances linked to the wrong periods cannot reconcile. Additional module case: Replay unchanged list_loans response at original scoped cut and compare strengthened qualification independently. Advance fiscal edition and preserve the requested historical cut. Expected: Read exact original observed liability edition, maturity window and current-currency roles; later refinancing proposals do not rewrite prior fiscal reads.

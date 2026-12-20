# cash_management.rs design contract

**Batch 070 implementation handoff reconciliation.** Preserve legacy internal projections using one amount and completed status; do not call them as observational cross-currency matching or external execution. See [operation contracts](../../../../../review/BATCH-070-OPERATION-INDEX.md) and [acceptance method](../../../../../review/BATCH-070-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Contract:** TRUST9-098 · **Owner lane:** Consumer-facing adapters and domains · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/treasury/src/cash_management.rs). Pinned path verified. Not a full source, call-site, profile, or runtime review.

## Owned behavior

Report approved cut and separate pending, restricted, reserved and available totals without duplicate attribution.

## Boundary and compatibility

The named service owns its own evidence and orchestration only; no new payment custody, permission, or ledger authority. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

CashAvailabilityUnknown keeps affected values unresolved. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST9-098-A1

One reserved and one restricted claim on same funds cannot both deduct blindly. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


## Reconciled implementation contract: Cash management

### Ownership

This file owns Cash management evidence projection and qualification only.

### Does not own

This file does not own Financing execution, trades, movement, legal rulings, external submission, access grants, or changing independent sources.

### Invariants

Preserve local account labels and historical response while available, restricted, and forecasted roles require independent source evidence.

### Integration

~~~text
Qualified cash/risk observations and dated assumptions
   ↓
Cash management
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

**Proposed; NotRun.** USD 100 available, EUR 100 restricted and USD 50 expected remain distinct. A pooled total or an internal status marked completed cannot report funds transferred or available. Additional module case: Replay unchanged list_accounts response at original scoped cut and compare strengthened qualification independently. Retain verified USD100, restricted EUR100 and expected USD50 in separate roles. Expected: Preserve local account labels and historical response while available, restricted, and forecasted roles require independent source evidence.

# lib.rs design contract

**Contract:** TRUST6-049 · **Owner lane:** Consumer-facing adapters and domains · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/receivables/src/lib.rs). Pinned path verified. Not a full source, call-site, profile, or runtime review.

## Owned behavior

Expose obligation inquiry and reconciliation without claiming posting ownership.

## Boundary and compatibility

The named service owns its own evidence and orchestration only; no new payment custody, permission, or ledger authority. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

ReceivableSourceUnqualified blocks derived financial statement claim. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST6-049-A1

Historical read cannot be reused to write a journal. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


## Public receivable status by qualified application

### Ownership

This file owns the compatibility facade joining provision, recovery and sales-ledger read projections.

### Does not own

This file does not own cash observation, assigning funds, issuing invoices or Ledger posting.

### Invariants

Provision and recovery values cannot substitute for admitted sales-ledger movements. The public read distinguishes gross outstanding and confirmed application from a verified cash receipt that has not applied to this item. Preserve existing compatibility response shapes.

### Integration

~~~text
Scoped sales-ledger movements and independently verified application refs
   ↓
Public receivable status by qualified application
   ↓
Receivables read clients
~~~

### Scalability

Use stable per-debtor cursors and resumable joins; incomplete scope remains incomplete rather than classifying unseen balances.

### Determinism

Freeze item edition, movement frontier and application identity; keep reversal linked to original allocation.

### Resource safety

Check Book and debtor scope before exposing or joining evidence; amounts cannot identify a receipt.

### Errors

ApplicationUnconfirmed; ItemScopeMismatch; CoverageIncomplete.

### Serialization

Keep gross, applied, still due, separate unapplied amount, and snapshot frontier with evidence refs.

### Testing

**Proposed; NotRun.** USD 100 due with USD 30 verified but unapplied remains USD 100; approved application leaves USD 70 once; a USD 5 reversal points to the original and yields USD 75 even on replay.

Provenance: pinned owner source, line 21; original design case `rust/crates/domains/receivables/RECEIVABLES-ACCEPTANCE-158.md#B`.

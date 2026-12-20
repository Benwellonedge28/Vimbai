# groups.rs design contract

**Batch 066 implementation handoff reconciliation.** This pinned module owns Book-scoped community savings groups. Do not use its membership as a Company consolidation perimeter, source-data grant or posting authority. See [operation contracts](../../../../../review/BATCH-066-OPERATION-INDEX.md) and [acceptance method](../../../../../review/BATCH-066-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Contract:** TRUST9-067 · **Owner lane:** Consumer-facing adapters and domains · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/partnerships/src/groups.rs). Pinned path verified. Not a full source, call-site, profile, or runtime review.

## Owned behavior

Group stable scoped partner IDs by effective affiliation; group presence does not grant access.

## Boundary and compatibility

The named service owns its own evidence and orchestration only; no new payment custody, permission, or ledger authority. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

PartnerGroupScopeMismatch prevents affiliation transfer. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST9-067-A1

Same display name in two entities remains two distinct membership references. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


## Reconciled implementation contract: Distinguish stored group payout rows from paid effects

### Ownership

This file owns read-only savings-group payout compatibility and independent proof of disbursement status.

### Does not own

This file does not own cash custody, paying members, owner authorizations, distribution execution or Ledger posting.

### Invariants

Pinned list_payouts reads up to 2000 Book-scoped stored rows and filters group ID; stored schedules, payout counts and cycle progression cannot certify disbursement. A qualified view admits only original eligible receipt evidence with scope/amount match and marks unavailable coverage explicitly.

### Integration

~~~text
BookScope, GroupId, stored payout schedule cut and independently verified receipt handles
   ↓
Distinguish stored group payout rows from paid effects
   ↓
Authorized savings-group report reviewer
~~~

### Scalability

Retain compatibility response limits; qualify full coverage only through bounded pages with verified cutoff.

### Determinism

Preserve original group and member identity, cycle and evidence cut rather than joining by displayed money alone.

### Resource safety

Check scoped visibility before returning payout metadata; do not execute transactions.

### Errors

ReceiptUnconfirmed or IncompleteCoverage leaves payout uncertain, not paid.

### Serialization

Versioned group, cycle and original scheduled payout ID; separate observed receipt and confirmation fields.

### Testing

**Proposed; NotRun.** Original profile GCX09: ending a cycle without payout remains unpaid or unknown. Rev176 P06: three USD20 pledges and only two verified receipts leave 40 confirmed and20 outstanding; a schedule row proposing60 supplies no proof of paid payout.

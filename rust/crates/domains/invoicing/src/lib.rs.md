# lib.rs design contract

**Contract:** TRUST6-043 · **Owner lane:** Consumer-facing adapters and domains · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/invoicing/src/lib.rs). Pinned path verified. Not a full source, call-site, profile, or runtime review.

## Owned behavior

Publish invoice issuance and calculation boundaries separately from ledger and settlement.

## Boundary and compatibility

The named service owns its own evidence and orchestration only; no new payment custody, permission, or ledger authority. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

InvoiceSettlementUnqualified cannot report settled without authoritative effect. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST6-043-A1

Draft client observes proposed totals and zero access to posting or settlement. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


## Invoice facade: billing eligibility is not issuance

### Ownership

This file owns the public separation of recurring billing proposals and frozen issued invoice results.

### Does not own

This file does not own stock acceptance, invoice-number reservation, settlement or posting.

### Invariants

A billing tick can request a candidate from accepted fulfilment only. Issued status requires the invoice owner’s durable result.

### Integration

~~~text
scheduled tick and fulfilment facts
   ↓
invoice public facade
   ↓
invoice owner and readers
~~~

### Scalability

Scope ticks by schedule and approved cut; apply bounded reads, not item count caps.

### Determinism

Freeze scope, original tick, accepted line identity and pricing basis; replay resolves original outcome.

### Resource safety

Refuse ambiguous acceptance scope; readback never charges a customer.

### Errors

AcceptanceUnqualified, OwnerReceiptMissing and TickPayloadConflict remain distinct.

### Serialization

Preserve tick, accepted quantities and units, exact pre-tax amount, candidate state and separate issuance evidence.

### Testing

Proposed; NotRun. Ten observed, seven accepted at USD 2: candidate USD 14. Replay cannot issue twice or trigger payment.

Provenance: pinned owner source, line 18; original design case `rust/crates/domains/invoicing/INVOICING-ACCEPTANCE-159.md#M`.

# sales_ledger.rs design contract

**Batch 067 implementation handoff reconciliation.** Preserve legacy replay behavior for generic debtor payment and refund DTOs; the proposed external refund of unapplied deposit does not reduce AR. See [operation contracts](../../../../../review/BATCH-067-OPERATION-INDEX.md) and [acceptance method](../../../../../review/BATCH-067-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Contract:** TRUST6-051 · **Owner lane:** Consumer-facing adapters and domains · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/receivables/src/sales_ledger.rs). Pinned path verified. Not a full source, call-site, profile, or runtime review.

## Owned behavior

Project owner-qualified invoice and receipt evidence to scoped receivables view without posting.

## Boundary and compatibility

The named service owns its own evidence and orchestration only; no new payment custody, permission, or ledger authority. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

ReceivableEvidencePending remains unreconciled without missing effect proof. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST6-051-A1

Lost receipt reply leaves pending; original resolution changes view once without duplicate amount. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


## Batch 113 readiness rider: Distinguish AR credit from refund of unapplied funds

[Review scope](../../../../../review/BATCH-113-SALE-STOCK-RECEIVABLES-PACKET.md). Existing design and scoped repository observations reconciled in this sale, stock and receivables packet. The following is proposed protected-profile behavior, not confirmation that all named fields, guarantees or latest routes already exist. Pinned source blob: `e08addd3177de0591d7ebdab9902380b06384c83`. Retain prior compatibility semantics and deliberately version any functional change.

**Owner and boundary:** Receivables interprets obligation; Payments observes external cash

**Typed input and preconditions:** MovementKind, origin event, BookScope, exact currency amount, owner application receipt; pinned legacy subtracts payments, credit notes, refunds and bad debt based on type..

**Required result:** Preserve legacy signed movements; protected typed effect joins correct obligation and separates cash observation/application.

**Failure/no-effect boundary:** A refund of unapplied funds does not alter AR and cannot trigger outgoing movement here.

**Acceptance cases (NotRun):**

- B113-12-A: Credit USD20 on AR100 leaves 80 without a cash receipt.
- B113-12-B: External refund USD10 from unused deposit has no AR effect.


## Receipt application and bounded linked reversal

### Ownership

This file owns the replay of qualified debtor application and reversal movements into outstanding balance.

### Does not own

This file does not own payment observation, refunds, Invoice issuance, Accounting recognition or authoritative Ledger posting.

### Invariants

Preserve legacy debtor_balance replay and literal movement labels. Admit a qualified movement only from the authorized application receipt bound to the specific obligation and debtor, Book and currency. A qualified reversal references the prior application and its remaining unreversed exact amount, not the receipt gross. Reversal cannot exceed that remainder across concurrent requests; an unapplied refund produces no debtor movement. If the application reply is lost, recover its original receipt rather than submit another movement.

### Integration

~~~text
Qualified application receipt and linked correction
   ↓
Sales Ledger scoped replay
   ↓
Debtor balance and reconciliation readers
~~~

### Scalability

Page immutable movements at a frozen cutoff and keep reversal linkage available even when display lists only recent movements.

### Determinism

Preserve the effective movement cut and original operation ID; stable owner ordering resolves competing reversals without inventing new balances.

### Resource safety

Use safe Rust and exact Money; request a guarded owner consume for remaining reversible value, not a read-then-write balance check.

### Errors

ApplicationUnverified, ReversalExceedsRemaining and MovementScopeMismatch leave existing qualified balances unchanged.

### Serialization

Carry obligation, debtor and Book IDs, applied/reversed exact values and currency, original application receipt, operation and effective cutoff.

### Testing

**Proposed; NotRun.** USD 100 due plus USD 30 observed stays USD 100 due until applied, then USD 70. A confirmed USD 5 reversal restores USD 75 once. Two proposed reversals for the final USD 25 cannot both be accepted.

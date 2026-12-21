# lib.rs design contract

**Contract:** TRUST6-047 · **Owner lane:** Consumer-facing adapters and domains · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/payments/src/lib.rs). Pinned path verified. Not a full source, call-site, profile, or runtime review.

## Owned behavior

Expose noncustodial observation and qualified reconciliation only; provider construction cannot make funds move.

## Boundary and compatibility

The named service owns its own evidence and orchestration only; no new payment custody, permission, or ledger authority. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

PaymentsProviderUnqualified blocks observed acceptance. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST6-047-A1

Same reference from unapproved provider gains no verification or payout. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


## Batch 113 readiness rider: Keep payment records non-custodial

[Review scope](../../../../../review/BATCH-113-SALE-STOCK-RECEIVABLES-PACKET.md). Existing design and scoped repository observations reconciled in this sale, stock and receivables packet. The following is proposed protected-profile behavior, not confirmation that all named fields, guarantees or latest routes already exist. Pinned source blob: `ad0abf1ce14a4c919f5351635b7454a7e03f1e81`. Retain prior compatibility semantics and deliberately version any functional change.

**Owner and boundary:** Payments domain owns observations only

**Typed input and preconditions:** Connection or terminal revision, BookScope and external observation evidence; pinned facade exports POS record keeping..

**Required result:** Record whether an externally observed payment or refund is original, verified or unqualified; neither instruction nor evidence triggers provider movement.

**Failure/no-effect boundary:** No custody, outgoing payment or provider initiation; no substitution for receivable application.

**Acceptance cases (NotRun):**

- B113-02-A: A payment observation may be recorded without reducing receivable pending separate approved matched application.
- B113-02-B: A requested refund event alone cannot be shown as money sent.


## Reconciled implementation contract: Lib

### Ownership

This file owns Lib evidence projection and qualification only.

### Does not own

This file does not own Financing execution, trades, movement, legal rulings, external submission, access grants, or changing independent sources.

### Invariants

The existing POS export stays noncustodial: an outside report acknowledgement is recorded evidence only; cash, provider card status, independent settlement, and inventory effects remain independently qualified.

### Integration

~~~text
Original scoped observation, qualified provider receipt and independent owner evidence
   ↓
Lib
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

**Proposed; NotRun.** A till reports USD 80 card acknowledgement and USD 20 cash observation; qualify only actual independent evidence for each tender. A local card or till status does not prove the combined USD 100 settled. Additional module case: Replay unchanged pub mod pos behavior or export at original scoped cut and compare strengthened qualification independently. USD80 card acknowledgment plus USD20 cash observation does not confirm combined USD100 settlement; keep tender evidence independent. Expected: The existing POS export stays noncustodial: an outside report acknowledgement is recorded evidence only; cash, provider card status, independent settlement, and inventory effects remain independently qualified.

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

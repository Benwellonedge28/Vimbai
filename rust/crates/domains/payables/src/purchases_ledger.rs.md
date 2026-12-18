# purchases_ledger.rs design contract

**Contract:** TRUST6-046 · **Owner lane:** Consumer-facing adapters and domains · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/payables/src/purchases_ledger.rs). Pinned path verified. Not a full source, call-site, profile, or runtime review.

## Owned behavior

Project exact purchase obligation and separate observed settlement evidence; retain links to original owner receipts.

## Boundary and compatibility

The named service owns its own evidence and orchestration only; no new payment custody, permission, or ledger authority. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

PayablesMatchAmbiguous remains unsettled. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST6-046-A1

Equal values against two vendor IDs cannot match by amount alone. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


## Batch 114 readiness rider: Keep observed discount separate from payable movement

[Review scope](../../../../../review/BATCH-114-PURCHASE-PAYABLES-PACKET.md). Existing design and scoped repository observations reconciled in this purchase and payables packet. The following is proposed protected-profile behavior, not confirmation that all named fields, guarantees or latest routes already exist. Pinned source blob: `09370238ad9837788e6b59136d6009787599f39f`. Retain prior compatibility semantics and deliberately version any functional change.

**Owner and boundary:** Payables and ledger effect owner

**Typed input and preconditions:** Book, Supplier, Bill, classified MovementKind, rate basis and exact owner receipt; pinned legacy invoice adds and debit note/payment reduce, some labels do not move balance..

**Required result:** Qualified application consumes remaining native bill and durable proof once; retain legacy arithmetic and shown tolerance separately.

**Failure/no-effect boundary:** Raw label, amount, or overage cannot authorize settlement.

**Acceptance cases (NotRun):**

- B114-09-A: Invoice USD100 and qualified applied USD30 leaves USD70.
- B114-09-B: Legacy discount USD10 with no movement cannot masquerade as posted debit note.

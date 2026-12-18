# invoices.rs design contract

**Batch 068 implementation handoff reconciliation.** Retain pinned invoice ID, status and cent-tolerance behavior on legacy routes; scheduled drafts do not reuse a legacy issue/post path. See [operation contracts](../../../../../review/BATCH-068-OPERATION-INDEX.md) and [acceptance method](../../../../../review/BATCH-068-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Contract:** TRUST6-042 · **Owner lane:** Consumer-facing adapters and domains · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/invoicing/src/invoices.rs). Pinned path verified. Not a full source, call-site, profile, or runtime review.

## Owned behavior

Separate draft and issued exact revision with single owner decision; retain stable line IDs and original source provenance.

## Boundary and compatibility

The named service owns its own evidence and orchestration only; no new payment custody, permission, or ledger authority. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

InvoiceRevisionConflict prevents second issue. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST6-042-A1

Two issue attempts under same revision produce one authoritative result. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


## Batch 113 readiness rider: Separate issued document and applied payment proofs

[Review scope](../../../../../review/BATCH-113-SALE-STOCK-RECEIVABLES-PACKET.md). Existing design and scoped repository observations reconciled in this sale, stock and receivables packet. The following is proposed protected-profile behavior, not confirmation that all named fields, guarantees or latest routes already exist. Pinned source blob: `335e05b4be96c757ee25c456bca5050f47399593`. Retain prior compatibility semantics and deliberately version any functional change.

**Owner and boundary:** Invoicing documents, Receivables applications and durable owner

**Typed input and preconditions:** Book, Customer, InvoiceId, Currency and doc revision, exact payment observation and application receipt; pinned requires customer and unique number and records invoice payments..

**Required result:** Retain issued identity and apply exact receipt once; expose pending receipts independently from qualified outstanding amount.

**Failure/no-effect boundary:** Duplicate or unknown owner application never credits twice or starts another identity.

**Acceptance cases (NotRun):**

- B113-09-A: Issued USD100 with qualified application USD30 leaves USD70.
- B113-09-B: Payment record USD30 without required posting/application evidence leaves qualified AR USD100.

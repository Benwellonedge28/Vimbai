# aged_receivables.rs design contract

## As built, 2026-12-27

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

What customers owe, and how late it is.

| Rule | Where it is tested |
| --- | --- |
| Every invoice and every receipt of the Book is read, not only the newest 5,000 | `what_is_owed_is_added_up_to_the_last_invoice_and_receipt` |
| Sales and receipts recorded before a change of the Book's money are read in the present one | No test of its own yet; the reading is tested through `ledger_book.rs` |

**Batch 073 implementation handoff reconciliation.** Retain legacy fallback ages and receipt allocation views; proposed qualification uses a named cut, scoped posted evidence and explicit missing-due state. See [operation contracts](../../../../../review/BATCH-073-OPERATION-INDEX.md) and [acceptance method](../../../../../review/BATCH-073-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 067 implementation handoff reconciliation.** Open-item outstanding after application is independently qualified; unapplied advance is displayed separately, never a guessed aging offset. See [operation contracts](../../../../../review/BATCH-067-OPERATION-INDEX.md) and [acceptance method](../../../../../review/BATCH-067-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Contract:** TRUST7-032 · **Owner lane:** Accounting · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/accounting/src/aged_receivables.rs). Pinned path verified. Not a full source, call-site, profile, or runtime review.

## Owned behavior

Age exact open invoices after qualified allocations at approved cut; absent dates classified separately.

## Boundary and compatibility

Accounting owns interpretation and posting proposals. Reuse Common Money and Calculations contracts; no duplicate posting authority. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

ReceivableDueDateUnknown not assumed old overdue. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST7-032-A1

No-date item remains unknown rather than oldest debt. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


## Batch 113 readiness rider: Show legacy allocation and authoritative application basis distinctly

[Review scope](../../../../../review/BATCH-113-SALE-STOCK-RECEIVABLES-PACKET.md). Existing design and scoped repository observations reconciled in this sale, stock and receivables packet. The following is proposed protected-profile behavior, not confirmation that all named fields, guarantees or latest routes already exist. Pinned source blob: `481609d9dd466a7333b7026d89965cd94612cc61`. Retain prior compatibility semantics and deliberately version any functional change.

**Owner and boundary:** Accounting owns presentation, Receivables owns application evidence

**Typed input and preconditions:** BookScope, cut, exact dates, original invoices, receipts, explicit allocations and complete source evidence; pinned view performs explicit then oldest-first inference..

**Required result:** Keep legacy inference view; protected report subtracts independently applied or explicitly designated amounts under approved policy and reports unapplied customer credit separately.

**Failure/no-effect boundary:** Never change an obligation or silently absorb other customer's credit from report. Invalid dates are counted as unavailable, not discarded.

**Acceptance cases (NotRun):**

- B113-07-A: No due date uses invoice date only under pinned compatibility and is labeled.
- B113-07-B: Unapplied same-customer receipt stays its own credit until accepted application, with no consumption from other customer.


## Preserve original receipt targeting and evidence

### Ownership

This file owns As-of exact AR aging.

### Does not own

This file does not own Executing collection or sending notices.

### Invariants

Legacy residual applies oldest first and missing due date falls back to invoice date. Qualified report must label inferred allocation separately and preserve missing due date.

### Integration

~~~text
Issued AR and qualified receipt effects
   ↓
Preserve original receipt targeting and evidence
   ↓
AR review
~~~

### Scalability

Page by scope and immutable invoice key.

### Determinism

Pin due date and known-at cut.

### Resource safety

No automatic contact.

### Errors

AllocationUnverified, ScopeMismatch.

### Serialization

Observed versus admitted receipts and date evidence.

### Testing

**Proposed; NotRun.** Two otherwise identical receipts of USD30 with distinct IDs remain distinct; neither can apply twice.

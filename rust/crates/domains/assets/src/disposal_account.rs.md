# disposal_account.rs design contract

## As built, 2026-12-27

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

Assets sold or scrapped, and the profit or loss on them.

| Rule | Where it is tested |
| --- | --- |
| The summary adds up every disposal, and an amount that cannot be read is an error | `the_summary_adds_up_to_the_last_disposal_and_refuses_an_amount_it_cannot_read` |
| Amounts are read and changed in the money the Book keeps now | No test of its own yet; tested in `rust/crates/platform/books/src/configuration/figures.rs` |

**Batch 059 implementation handoff reconciliation.** Legacy posted disposal stores a journal-shaped payload; only a qualifying Ledger Services outcome establishes durable posting in the pilot. See [operation contracts](../../../../../review/BATCH-059-OPERATION-INDEX.md) and [acceptance method](../../../../../review/BATCH-059-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Contract:** TRUST8-038 · **Owner lane:** Assets · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/assets/src/disposal_account.rs). Pinned path verified. Not a full source, call-site, profile, or runtime review.

## Owned behavior

Reference exact disposal event, asset value and approved consideration for accounting proposal; owner receipts decide financial completion.

## Boundary and compatibility

Assets owns the scoped asset register and lifecycle observations; Accounting owns interpretation, and Ledger authority confirms postings. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

AssetDisposalBasisIncomplete keeps unresolved no effect. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST8-038-A1

Disposal costs omitted: proposal not certified even if sale consideration is known. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


## Batch 114 readiness rider: Preserve acquisition through disposal lineage

[Review scope](../../../../../review/BATCH-114-PURCHASE-PAYABLES-PACKET.md). Existing design and scoped repository observations reconciled in this purchase and payables packet. The following is proposed protected-profile behavior, not confirmation that all named fields, guarantees or latest routes already exist. Pinned source blob: `bc510fc2431369c87a15d799af4a2d2ab2f7eaed`. Retain prior compatibility semantics and deliberately version any functional change.

**Owner and boundary:** Assets custody and Accounting interpretation

**Typed input and preconditions:** AssetId, OriginalCostRef, disposal authorization, qualified proceeds and ledger receipt; pinned exact NBV and separate disposal records..

**Required result:** Link exact original and disposed asset under stable scoped operation. Qualified realized result requires independent proceeds and commit proof.

**Failure/no-effect boundary:** Truncated compatibility reference is not dedupe identity; equal proceeds not cash evidence.

**Acceptance cases (NotRun):**

- B114-21-A: Two assets with same short prefix dispose under distinct stable identities.
- B114-21-B: Proceeds equal NBV yields zero difference classification without proving external cash.


## Dispose journal preview and durable posting receipt

### Ownership

This file owns disposal proposal and reconciliation from confirmed owner receipts.

### Does not own

This file does not own physical retirement, proceeds custody, Accounting recognition or journal creation authority.

### Invariants

Legacy post_and_record writes posted text with a DISP reference while creating a domain record. Preserve it as compatibility, not a journal receipt. Qualified derecognition must name the scoped asset, authorized treatment and Ledger Services receipt; a quote is not proceeds or proof of actual sale and missing proceeds must not default to verified zero.

### Integration

~~~text
Asset retirement/consideration and accounting receipts
   ↓
Dispose journal preview and durable posting receipt
   ↓
Asset disposal and financial evidence reports
~~~

### Scalability

Page proposal and receipt references by immutable scoped asset cut.

### Determinism

Pin asset revision, original decision, currency and valuation cutoff; correct through explicit successor.

### Resource safety

Use exact Money and resolve lost posting acknowledgement through original operation, never submit again here.

### Errors

ConsiderationUnknown, PostingUnverified, DisposalScopeMismatch.

### Serialization

Asset/disposal IDs, exact consideration with evidence state, separate physical and posting state, receipt ref.

### Testing

**Proposed; NotRun.** Retirement with a USD 300 quote and a synthetic-looking DISP reference remains retired but not settled or financially derecognized.

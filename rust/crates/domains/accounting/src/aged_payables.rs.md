# aged_payables.rs design contract

## As built, 2026-12-27

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

What is owed to suppliers, and how late it is.

| Rule | Where it is tested |
| --- | --- |
| Every bill and every payment of the Book is read, not only the newest 5,000 | `what_is_owed_is_added_up_to_the_last_bill` |
| Bills and payments recorded before a change of the Book's money are read in the present one | No test of its own yet; the reading is tested through `ledger_book.rs` |

**Contract:** TRUST7-031 · **Owner lane:** Accounting · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/accounting/src/aged_payables.rs). Pinned path verified. Not a full source, call-site, profile, or runtime review.

## Owned behavior

Group actual outstanding eligible obligations into disjoint date buckets; report unapplied credits separately.

## Boundary and compatibility

Accounting owns interpretation and posting proposals. Reuse Common Money and Calculations contracts; no duplicate posting authority. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

PayablesCoverageIncomplete blocks certification. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST7-031-A1

Missing settlement page prevents certified total; 30-day boundary member appears once. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


## Batch 114 readiness rider: Distinguish inferred legacy aging and posted application

[Review scope](../../../../../review/BATCH-114-PURCHASE-PAYABLES-PACKET.md). Existing design and scoped repository observations reconciled in this purchase and payables packet. The following is proposed protected-profile behavior, not confirmation that all named fields, guarantees or latest routes already exist. Pinned source blob: `3fef8e2e869429c3f90879d161bd04042d398a0d`. Retain prior compatibility semantics and deliberately version any functional change.

**Owner and boundary:** Accounting reads qualified AP

**Typed input and preconditions:** BookScope, AsOf, original bill/due dates, exact OpenItems, actual AllocationReceipt and unaged records; pinned linked-then-oldest compatibility logic..

**Required result:** Keep compatibility attribution; qualified basis identifies current applied owner outcomes and separates excess supplier credit and unaged records.

**Failure/no-effect boundary:** Unlinked payment legacy allocation is not posting authority. Do not hide malformed dates.

**Acceptance cases (NotRun):**

- B114-11-A: Unlinked USD30 can allocate in legacy report but not reduce protected AP absent qualified application.
- B114-11-B: Verified overpayment120 on bill100 preserves excess20 on that same supplier independently.


## Keep qualified AP aging tied to source allocations

### Ownership

This file owns As-of exact supplier aging.

### Does not own

This file does not own Admitting supplier payment or cash.

### Invariants

Legacy bill-specific payment then oldest bill and own-date fallback are compatibility only. Qualified aging requires the AP allocation revision and distinguishes undated or unreadable date.

### Integration

~~~text
Admitted bills and applied capacity receipts
   ↓
Keep qualified AP aging tied to source allocations
   ↓
AP review
~~~

### Scalability

Page by stable supplier/bill IDs.

### Determinism

Freeze due-date policy and effective cut.

### Resource safety

No cross-currency netting.

### Errors

CoverageIncomplete, DateUnqualified.

### Serialization

Bill/date provenance and original receipt IDs.

### Testing

**Proposed; NotRun.** USD25 with independently allocated USD10 ages USD15; merely observed USD10 leaves USD25.

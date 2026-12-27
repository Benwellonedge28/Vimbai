# stock_adjustments.rs design contract

## As built, 2026-12-27

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

What a stock count found, written into the books.

| Rule | Where it is tested |
| --- | --- |
| Every adjustment is posted with a journal entry, once for an item and a day | The tests in the file |
| The list is in the money the Book keeps now | `what_was_begun_before_a_change_is_posted_in_the_money_it_was_begun_in` in `rust/apps/api-server/tests/money_of_the_book_http.rs` |

**Batch 064 implementation handoff reconciliation.** Preserve existing stock count adjustment behavior; cost-only corrections must not dispatch a stock count adjustment or change quantity. See [operation contracts](../../../../../review/BATCH-064-OPERATION-INDEX.md) and [acceptance method](../../../../../review/BATCH-064-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Contract:** TRUST7-053 · **Owner lane:** Accounting · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/accounting/src/stock_adjustments.rs). Pinned path verified. Not a full source, call-site, profile, or runtime review.

## Owned behavior

Consume verified stock movement and qualified valuation, no direct edits to inventory owner or zero imputation.

## Boundary and compatibility

Accounting owns interpretation and posting proposals. Reuse Common Money and Calculations contracts; no duplicate posting authority. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

StockValuationUnavailable blocks accounting effect. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST7-053-A1

Inventory observation arrives before valuation; no qualified posting. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


## Keep monetary journal and physical count separate

### Ownership

This file owns Evidence-backed stock-adjustment intent.

### Does not own

This file does not own Stock quantity mutation or AP credit.

### Invariants

Legacy adjust accepts declared positive money, dated scope and direction; it does not infer historical layer cost. Qualified value and warehouse receipt independently evidenced.

### Integration

~~~text
Approved count variance and valued basis
   ↓
Keep monetary journal and physical count separate
   ↓
Accounting and Ledger Services
~~~

### Scalability

Page immutable receipts by cut.

### Determinism

Pin directed exact Money and book month.

### Resource safety

Never reapply on timeout.

### Errors

CostUnknown, ClosedPeriod, OutcomeUnknown.

### Serialization

Count, movement, cost and journal references separately.

### Testing

**Proposed; NotRun.** Lost USD5 stock journal reply resolves original ID once; warehouse movement alone not proof.

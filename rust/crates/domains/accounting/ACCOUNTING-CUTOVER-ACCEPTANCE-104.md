# Ownership

This file owns Rev104 acceptance fixtures for Accounting and its Ledger Services and Ledger Core handoffs.

# Does not own

This file does not own policy approval, Ledger posting, source records or provider qualification.

# Invariants

Run each fixture with explicit Book scope, pinned policy, exact typed Money and an independent posting check. Record original intent keys and source revision before inducing failures. Draft and posted effects remain distinct.

# Integration

```text
Qualified source fixture
   ↓
Accounting acceptance harness
   ↓
Ledger receipt, stored outcome and independent reconciliation
```

# Scalability

No semantic limit is imposed on history covered. Include one paginated fixture with a boundary on a business key and a stale continuation refusal.

# Determinism

The reference run fixes effective dates and approved source revisions. Re-run recovery fixtures with duplicate delivery and two independent consumers.

# Resource safety

Execute against disposable fixtures. Scope failure injection to the test store and do not touch production Books.

# Errors

Track Pass, Failed, Blocked and NotRun separately. An absent backend or a skipped case is never Pass.

# Serialization

Capture schema versions, canonical Money and stable IDs in the evidence. Do not publish raw private documents, employee facts or credentials.

# Testing

## Handoff qualification

ACC104-06: EUR40 at USD1.20/EUR against carrying USD1.10 yields USD48 consideration and USD4 asset gain; EUR60 and USD66 remain without duplicate replay application.

Pinned owner: `rust/crates/domains/accounting/Cargo.toml`. Use only isolated synthetic fixtures. The original named cases are preserved and remain **NotRun**. Static checks do not qualify implementation.

Baseline at `2187ba166dcc30a77bdfd54f24547caff9a3f0cb`: 32 Ledger Core, 20 Ledger Services and 461 Accounting library tests passed. These do not execute the scenarios below.

## ACC104-01

**Accruals | NotRun.** A USD 100 service estimate is posted, then an approved USD 120 bill matches it. Reverse USD 100 once, retain the original posted estimate and the USD 120 bill, and show USD 20 variance. Lost reversal reply does not cause another posting.

## ACC104-02

**Assets | NotRun.** Cost USD 120, residual USD 20 and 10 eligible equal periods yield USD 10 each. At USD 20 carrying amount a further charge is zero; remain in the register unless separately approved for derecognition.

## ACC104-03

**Expenses | NotRun.** A USD 90 future-benefit component and USD 30 current-consumption component of the same qualified charge must not both be expensed. An unverified reimbursement payment leaves the approved liability outstanding.

## ACC104-04

**Cost Accounting | NotRun.** A USD 120 qualified pool with drivers 1 and 2 allocates USD 40 and USD 80. A measured total driver of zero leaves USD 120 unallocated; nonexistent driver evidence leaves the calculation pending.

## ACC104-05

**Dimensions | NotRun.** A 60/40 split of USD 100 yields USD 60 and USD 40. Renaming a department keeps its ID and does not create a second USD 60 result.

## ACC104-06

**Foreign Currency | NotRun.** EUR 100 initially at USD 1.10/EUR carries USD 110. Apply accepted EUR 40 at USD 1.20/EUR with no intervening remeasurement: USD 48 consideration, USD 44 carrying portion, USD 4 gain on an asset, EUR 60 and USD 66 remain. Replay does not consume residual twice.

## ACC104-07

**Chart | NotRun.** If B is already beneath A, moving A beneath B at the same revision is rejected without modifying either account. Archiving an account with posted history removes it from new selection but preserves its lookup.

## ACC104-08

**Continuous | NotRun.** Two cuts differ in ledger or policy revision. Reject final publication on mixed evidence even when net income coincides. Replay the same qualified event twice and expose one projected financial effect.

## ACC104-09

**Periods | NotRun.** USD 1,000 posted income and USD 300 posted expense yield USD 700 net to retained earnings under the fixture policy. Simulate loss of reply after commit: find the original journal, verify reconciled opening evidence, and never issue a second close.

## ACC104-10

**Reliability | NotRun.** Restore identical totals with different source-to-receipt links. Block activation until correct links and original postings reconcile. Never treat amount equality as verified identity.

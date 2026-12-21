# Ownership

This file owns Rev105 staged acceptance evidence for the Accounting design changes.

# Does not own

This file does not own framework authority, ledger commitments, or approval.

# Invariants

Each fixture fixes scope, source manifest, decision revision and exact Money. Inspect actual effect identity and coverage, not only end-state balances.

# Integration

```text
Pinned source fixtures
   ↓
Accounting acceptance harness
   ↓
Verified view, receipt and reconciliation evidence
```

# Scalability

No semantic limit is imposed on fixture scope. Include a paged evidence fixture that crosses a natural member/key boundary.

# Determinism

Pin effective cutoffs and rerun after explicit replay or input-order reversal where stated.

# Resource safety

Use isolated fixtures, bounded datasets per case and controlled interruption only in the test store.

# Errors

Record Blocked or NotRun when required inputs or backends were not exercised. A green unchanged baseline does not replace acceptance.

# Serialization

Keep exact amounts, units, stable IDs and decision revisions in evidence; use synthetic parties and credentials.

# Testing

## Handoff qualification

ACC105-04: unknown cost cannot yield verified gross profit; verified zero cost leaves USD100 gross profit on USD100 net sales.

Pinned owner: `rust/crates/domains/accounting/Cargo.toml`. Use only isolated synthetic fixtures. The original named cases are preserved and remain **NotRun**. Static checks do not qualify implementation.

Baseline `2187ba166dcc30a77bdfd54f24547caff9a3f0cb`: 32 Ledger Core, 20 Ledger Services and 461 Accounting library tests passed. The new tests below were not executed.

## ACC105-01

**Ageing | NotRun.** A bill due 2026-01-31 is current on Jan 31 and begins overdue on Feb 1. A second item with no due-date evidence remains undated.

## ACC105-02

**Bookkeeping | NotRun.** An approved USD 50 intent is amended to USD 60 before submitting. Reject the old approval; if the approved USD 60 submission times out after commit, recover its original receipt.

## ACC105-03

**Extensions | NotRun.** A provider missing the required disclosure capability is not activated for that purpose even if its schema can be decoded. Prior qualified providers remain unaffected.

## ACC105-04

**Measures | NotRun.** USD 100 recognized net sales with unknown cost coverage cannot produce verified gross profit. Verified cost explicitly equal to zero produces USD 100 gross profit.

## ACC105-05

**Migration | NotRun.** Two invoices of USD 50 have crossed party links in the candidate. Opening and closing control totals agree but cutover is refused.

## ACC105-06

**Payables | NotRun.** A USD 100 bill and independently verified USD 30 payment remain USD 100 due before application, USD 70 after one application, and USD 70 after replay.

## ACC105-07

**Progress | NotRun.** Posting is verified for 2 of 3 required items. Keep one unresolved even when all three background executions returned successfully.

## ACC105-08

**Public Sector | NotRun.** Authorization USD 1,000; commitment USD 300; actual USD 120 linked to it: remaining commitment USD 180, uncommitted authority USD 700 under the fixture policy; no additional USD 120 reserved.

## ACC105-09

**Reconciliation | NotRun.** Two USD 75 entries with equal eligible match score and no unique business key remain ambiguous; reordering input does not promote either to verified match.

## ACC105-10

**Reporting | NotRun.** Two trial balances sum to USD 100 debit and USD 100 credit. One omits a balanced USD 20 entry required by the coverage manifest; only the complete view may be marked complete.

## ACC105-11

**Specialised | NotRun.** A signed lease with unverified commencement must not produce a commencement posting; a later qualified commencement with USD 500 approved basis produces one intent without asserting settlement.

## ACC105-12

**Subsidiary Journals | NotRun.** Duplicate accepted purchases with the same source identity and exact intent return the original result. Changed amount under that key conflicts and cannot create a new liability.

## ACC105-13

**Suspense | NotRun.** A USD 100 suspense balance with an authorized USD 60 clearance remains USD 40 unresolved only after verified posting. The same clearance replay leaves USD 40.

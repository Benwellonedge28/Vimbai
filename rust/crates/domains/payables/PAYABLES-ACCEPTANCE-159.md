# Ownership

This file owns acceptance for 1,104 new Payables file contracts at `2187ba166dcc30a77bdfd54f24547caff9a3f0cb` and compatibility with existing implementations.

# Does not own

This file does not own supplier funds, payment execution, custody, Banking observations, Accounting recognition, authoritative ledger posting, budget reservations or access grants.

# Invariants

Existing [purchases ledger](src/purchases_ledger.rs) replays scoped creditor movements; unknown and some legacy discount types move nothing and the legacy reconciliation accepts differences under one cent. Preserve legacy outputs, but new qualified controls need typed movement and explicit exact residual policy. Existing [expenses](src/expenses.rs) first stores claims pending and bases summaries on a bounded listing. New qualified totals must account for complete scoped history; approval never substitutes for reimbursement or posted expense evidence.

- `src/expenses/mod.rs` (planned; not in the current draft) overlaps [expenses.rs](src/expenses.rs). Keep the flat root active, add children first and move the root only atomically with public compatibility verified.
- `src/purchases_ledger/mod.rs` (planned; not in the current draft) overlaps [purchases_ledger.rs](src/purchases_ledger.rs). Keep the flat root active, add children first and move the root only atomically with public compatibility verified.

# Integration

```text
repository-pinned owner references and isolated synthetic fixtures
   ↓
Payables qualification and recovery
   ↓
qualified cash evidence and accounting owners
```

Implement explicit typed owner interfaces and receipt requirements first, then durable effect qualification, read projections, compatibility and cutover.

# Scalability

No semantic limit is imposed on legitimate records. Exercise 501+ authorized fixture entries with scoped budgets and preserve per-account and per-edition evidence.

# Determinism

Freeze source snapshots, scoped identities, exact amounts, policy editions and original operations. Run fail-and-retry cases with expected receipts and cutoffs.

# Resource safety

Use safe Rust and isolated fixture systems. Use only synthetic source records and inert providers. No live funds instructions, authorization, capture, remittance, collection action, financial posting or sending of notices.

# Errors

Record Pass, Fail, Blocked and NotRun per fixture and backend. Existing tests and structural verification do not qualify new controls.

# Serialization

Fixture evidence carries version, owner source, scoped reference, currency/unit, exact amounts, status and qualifying receipt.

# Testing

## Handoff qualification

Under case C, an accrual and invoice each for USD 100 do not qualify a USD 200 liability when linked to the same event. Scope and exact source linkage must qualify before replacement or reversal. All named cases below are proposed and remain NotRun; existing Rust or API behavior does not constitute qualification. Execute them only in isolated synthetic fixtures.

## A

**NotRun.** A USD 100 accepted supplier bill is one open item. A repeat invoice import does not double it; a same-number bill from another qualified creditor remains distinct.

## B

**NotRun.** Ten units are ordered at USD 2, but only seven accepted; USD 14 supported and USD 6 disputed. Never pass the full USD 20 on dispatch evidence alone.

## C

**NotRun.** Record a USD 100 qualified accrual and receive an invoice matching the same fact. Correlate it before reversal or replacement so the reporting view never counts USD 200 from one obligation.

## D

**NotRun.** USD 100 due and observed USD 30 payment remain USD 100 due until verified application. Applying once makes USD 70 due; duplicate retry cannot reduce it again or mark the rest paid.

## E

**NotRun.** A USD 10 return request on an issued USD 100 bill does not reduce it. Authorized correction can produce USD 90 once through owner decisions, preserving original bill and evidence.

## F

**NotRun.** A USD 50 claim with a USD 20 advance is pending; do not treat USD 30 as paid. Only verified advance application and independent reimbursement evidence qualify the balance.

## G

**NotRun.** Read 501 eligible items at fixed cutoff; paginated totals reconcile to original snapshot. If the final page is unavailable, call the output incomplete rather than reporting fully verified totals.

## H

**NotRun.** An amended bill is R2 while an approved digest applies to R1. Revalidate current scope and require R2 approval; do not execute a payment from either decision.

## J

**NotRun.** Apply an allocation, lose its reply, then recover the original receipt once. A migration whose balances agree but creditor IDs swapped must stay blocked.

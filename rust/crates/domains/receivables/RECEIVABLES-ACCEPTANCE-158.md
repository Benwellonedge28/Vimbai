# Ownership

This file owns acceptance for 1,252 new Receivables file contracts at `2187ba166dcc30a77bdfd54f24547caff9a3f0cb` and compatibility with existing implementations.

# Does not own

This file does not own billing/issue authority, bank observations, provider settlement, Accounting recognition, Ledger posting, grants or external collection. It never moves money.

# Invariants

Existing [sales ledger](src/sales_ledger.rs) replays debtor balances from recorded transactions and applies legacy movement types; do not let an observed but unapplied receipt enter that movement source by default. Existing [bad-debt recoveries](src/bad_debts.rs) use legacy recovered totals; future qualified recoveries need independent cash and posting evidence. [Invoicing](../invoicing/src/invoices.rs) records a payment against an invoice and explicitly does not post a journal; keep that distinction.

- `rust/crates/domains/receivables/src/bad_debts/mod.rs.md` (planned; not present at the pinned draft head) overlaps [bad_debts.rs](src/bad_debts.rs). Keep the flat root active, add children first and move the root only atomically with public compatibility verified.
- `rust/crates/domains/receivables/src/sales_ledger/mod.rs.md` (planned; not present at the pinned draft head) overlaps [sales_ledger.rs](src/sales_ledger.rs). Keep the flat root active, add children first and move the root only atomically with public compatibility verified.

# Integration

```text
repository-pinned owner references and isolated synthetic fixtures
   ↓
Receivables qualification and recovery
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

B: verified but unapplied USD30 does not change USD100 due; one application makes USD70 due, one linked USD5 reversal makes USD75.

Pinned owner: `rust/crates/domains/receivables/Cargo.toml`. Use only isolated synthetic fixtures. The original named cases are preserved and remain **NotRun**. Static checks do not qualify implementation.

## A

**NotRun.** An issued USD 100 invoice appears once when accepted by its owner; a retry cannot add another USD 100. A quote with equal number or name under another Book never joins it.

## B

**NotRun.** USD 100 due and USD 30 verified but unapplied leaves USD 100 due. Qualified application makes USD 70 due and retry leaves it there. A USD 5 reversal points to original and raises amount due to USD 75 once.

## C

**NotRun.** Two equal USD 100 receivables link to the wrong debtors; reconciliation blocks despite equal control totals. Missing ledger reply must resolve by original operation.

## D

**NotRun.** A contract's amended rate is not retroactive unless explicitly authorized; old events retain their original basis. Missing verified FX cannot be replaced by rate 1.

## E

**NotRun.** A debtor promises USD 50 and disputes USD 20 of a USD 100 invoice. Keep USD 100 open with separate promise/dispute labels; no funds, external message or write-off occurs.

## F

**NotRun.** USD 100 gross and USD 20 allowance are not a USD 20 receipt or write-off. A subsequent verified recovery must attach to its original written-off item and count only once.

## G

**NotRun.** Read 501 eligible items over scoped pages. A partial response cannot claim completeness or show zero outstanding; late movements enter a new snapshot.

## H

**NotRun.** A reviewer loses authorization after a recovery document is queued for view. Prevent both body and existence disclosure; old approval is not reused.

## J

**NotRun.** An OCR candidate amount is uncertain, so no receivable movement is accepted. Two snapshots with same totals but swapped debtors block cutover.

## K

**NotRun.** Apply a receipt, then lose reply. Recover by original operation and compare exact durable effect; duplicate retry cannot reduce balance again.

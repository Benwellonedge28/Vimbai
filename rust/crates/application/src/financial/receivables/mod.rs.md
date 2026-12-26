# Receivables: `src/financial/receivables`

Design only. No Rust file named here exists and every test is **NotRun**. This one page specifies every file in the folder. Governed by [the master design](../../../APPLICATION-DESIGN.md).

## Purpose and scope

What customers owe. The owner is `domains/receivables`; ageing and write-off are in `domains/accounting`.

What `_binding`, `_observation`, `_coordination` and `_completion` mean in a file name is defined once, in [Use cases](../../use_cases/mod.rs.md).

## Files

| File | What it does |
| --- | --- |
| `receivable_recognition.rs` | A customer now owes, because of an invoice or an agreement. |
| `receivable_allocation.rs` | Put a receipt against the invoices it pays. The only place a customer receipt is allocated. |
| `receivable_adjustment.rs` | Discount allowed, small difference or dispute. |
| `ageing_query_binding.rs` | How long each amount has been owed, from `aged_receivables.rs`. |
| `impairment_coordination.rs` | Expected losses, by the Book's policy, from `doubtful_debts.rs`. |
| `write_off_coordination.rs` | Give up on a debt, with approval, through `bad_debts.rs`. |
| `receivable_reconciliation.rs` | Customer balances against the control account. |

Each `mod.rs` in this folder declares its files and holds no logic. Names of types and functions are provisional.

## Rules

- Allocation follows what the customer said. Without that, the Book's setting applies (oldest first, for example). What is left stays as credit.
- A part payment in another currency uses `cleared_by` in `fx_balances.rs`, with what was already paid, so the last part leaves no odd cent.
- Writing off does not cancel the customer's debt in law. A later receipt is income, not an error.

## Errors

`ExceedsReceipt`, `AlreadyAllocated`, `ApprovalRequired`.

## Acceptance (NotRun)

| Id | Case | Expected |
| --- | --- | --- |
| RCV-01 | Receipt 150.00 for invoices of 100.00 and 80.00 | First cleared, 30.00 left on the second |
| RCV-02 | Foreign invoice paid in three parts | Cleared parts add up exactly |
| RCV-03 | Written off, then paid | Recovery recorded; the write-off stays |
| RCV-04 | Customers total 5,000.00, control account 4,990.00 | Gap of 10.00 |

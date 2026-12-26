# Payables: `src/financial/payables`

Design only. No Rust file named here exists and every test is **NotRun**. This one page specifies every file in the folder. Governed by [the master design](../../../APPLICATION-DESIGN.md).

## Purpose and scope

What the Book owes suppliers. The owner is `domains/payables`; ageing is in `domains/accounting/src/aged_payables.rs`.

What `_binding`, `_observation`, `_coordination` and `_completion` mean in a file name is defined once, in [Use cases](../../use_cases/mod.rs.md).

## Files

| File | What it does |
| --- | --- |
| `payable_recognition.rs` | A supplier is now owed. |
| `supplier_invoice_binding.rs` | The supplier's invoice, as captured by Procurement or scanned. |
| `payable_adjustment.rs` | Discount received, short delivery or dispute. |
| `credit_note_binding.rs` | The supplier's credit note against the bill it corrects. |
| `settlement_observation.rs` | Evidence that the supplier was paid. |
| `payable_allocation.rs` | Which bills a payment covers. |
| `ageing_query_binding.rs` | What is due, and when. |
| `payable_reconciliation.rs` | Supplier balances against the control account, and against a supplier's statement. |

Each `mod.rs` in this folder declares its files and holds no logic. Names of types and functions are provisional.

## Rules

- The same supplier and invoice number twice is held as a possible duplicate, for a person to decide.
- A bill for stock already received settles the goods-received amount. It does not add the stock again.
- Vimbai records payment. It does not send money (ADR-005).

## Errors

`PossibleDuplicate(existing)`, `ExceedsOutstanding`, `CreditNoteUnmatched`.

## Acceptance (NotRun)

| Id | Case | Expected |
| --- | --- | --- |
| PAY-01 | Invoice 114 from one supplier entered twice | Second held, first named |
| PAY-02 | Credit note for an unknown bill | Kept as unmatched credit |
| PAY-03 | Payment reported, not confirmed | Shown as `Reported`; not described as confirmed |

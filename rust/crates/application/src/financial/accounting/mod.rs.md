# Accounting: `src/financial/accounting`

Design only. No Rust file named here exists and every test is **NotRun**. This one page specifies every file in the folder. Governed by [the master design](../../../APPLICATION-DESIGN.md).

## Purpose and scope

Passes accounting work to `domains/accounting` and returns its answer. Recognition, measurement, IFRS, IPSAS and national rules stay there.

What `_binding`, `_observation`, `_coordination` and `_completion` mean in a file name is defined once, in [Use cases](../../use_cases/mod.rs.md).

## Files

| File | What it does |
| --- | --- |
| `recognise_transaction.rs` | Ask for the treatment of an event and receive a prepared instruction. |
| `journal_submission.rs` | Submit a journal a person wrote, through `create_entry` in `ledger_book.rs`. |
| `adjustment_coordination.rs` | An adjusting entry with its reason and supporting calculation. |
| `accrual_coordination.rs` | Record and later reverse an accrual, through `accruals.rs`. |
| `prepayment_coordination.rs` | Record a prepayment and release each period's share, through `accruals.rs`. |
| `correction_coordination.rs` | Reverse an entry and post its replacement as one act. |
| `reversal_coordination.rs` | Reverse one entry, through `reverse_entry`. |
| `reclassification_coordination.rs` | Move an amount between purposes without changing profit already reported in a closed period. |
| `opening_balance_coordination.rs` | Post opening balances once, through `opening_balances.rs`. |
| `accounting_policy_binding.rs` | The Book's chosen policies and the revision used. |
| `accounting_standard_binding.rs` | Which standard the Book reports under. |
| `account_resolution_binding.rs` | Account by purpose, including one Accounting creates because a posting needs it (ADR-015). |
| `recognition_completion.rs` | Every recognised part has a receipt, or a stated reason for having no posting. |

Each `mod.rs` in this folder declares its files and holds no logic. Names of types and functions are provisional.

## Rules

- Reversal and replacement are one operation. If the replacement is refused, the reversal is not left standing alone without being reported.
- Releasing a prepayment twice for one period is refused by Accounting and answered here as `AlreadyDone`.
- Opening balances that do not balance are refused. No balancing line is invented.

## Errors

Accounting's own refusals, plus `ReplacementRefused(reversal_receipt)`.

## Acceptance (NotRun)

| Id | Case | Expected |
| --- | --- | --- |
| ACC-01 | Release November's prepayment twice | Second answers `AlreadyDone` |
| ACC-02 | Replacement refused after reversal | `PartiallyCompleted`, naming the reversal |
| ACC-03 | Opening balances out by 0.01 | Refused with the difference |
| ACC-04 | Chart calls the sales account "Turnover" | Found by purpose |

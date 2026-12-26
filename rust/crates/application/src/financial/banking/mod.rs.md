# Banking: `src/financial/banking`

Design only. No Rust file named here exists and every test is **NotRun**. This one page specifies every file in the folder. Governed by [the master design](../../../APPLICATION-DESIGN.md).

## Purpose and scope

Matching what the bank says to what the Book says. The owner is `domains/banking`.

What `_binding`, `_observation`, `_coordination` and `_completion` mean in a file name is defined once, in [Use cases](../../use_cases/mod.rs.md).

## Files

| File | What it does |
| --- | --- |
| `statement_import.rs` | Bring in a statement file or feed, through `reconciliation.rs` or `bank_feed.rs`. |
| `transaction_observation.rs` | One bank line as reported by the bank. |
| `deposit_recording.rs` | Money paid in. |
| `withdrawal_recording.rs` | Money taken out. |
| `transfer_recording.rs` | Between two of the Book's own accounts: one event with two sides. |
| `bank_charge_recognition.rs` | A charge the Book did not know about. |
| `interest_recognition.rs` | Interest earned or charged. |
| `statement_reconciliation.rs` | Match lines to entries, and explain what is left. |
| `banking_completion.rs` | Statement balance equals Book balance plus the listed differences. |

Each `mod.rs` in this folder declares its files and holds no logic. Names of types and functions are provisional.

## Rules

- Importing the same statement again adds nothing. Lines are recognised by the bank's reference, or by date, amount and position when it gives none.
- A suggested match is a suggestion until accepted, by a person or by a rule the Book set.
- A transfer that appears on both statements is recorded once.

## Errors

`StatementOverlaps`, `BalanceDoesNotFollow` (opening differs from the last closing), `UnmatchedRemain(count)`.

## Acceptance (NotRun)

| Id | Case | Expected |
| --- | --- | --- |
| BNK-01 | Same file twice | No new lines |
| BNK-02 | A page is missing | `BalanceDoesNotFollow` |
| BNK-03 | Transfer seen in both accounts | One entry |
| BNK-04 | Two identical 10.00 payments on one day | Both kept |

# Recording a transaction: `src/financial/transaction_recording`

Design only. No Rust file named here exists and every test is **NotRun**. This one page specifies every file in the folder. Governed by [the master design](../../../APPLICATION-DESIGN.md).

## Purpose and scope

A person says what happened. Vimbai works out the accounting (ADR-013, decision 3). The owner is Accounting: `record_fact` in `domains/accounting/src/facts.rs` does this today.

What `_binding`, `_observation`, `_coordination` and `_completion` mean in a file name is defined once, in [Use cases](../../use_cases/mod.rs.md).

## Files

| File | What it does |
| --- | --- |
| `record_transaction.rs` | The use case: record one fact and answer with what was posted. |
| `transaction_submission.rs` | Input: what happened, when, how much, with whom, and any document. No account numbers. |
| `source_document_binding.rs` | The receipt, bill or message behind the fact. Optional, and its absence is shown. |
| `counterparty_binding.rs` | Finds the customer or supplier. An unknown name is offered for creation, never created silently. |
| `economic_event_binding.rs` | Matches the words used to a kind of event Accounting knows. |
| `recognition_binding.rs` | Asks Accounting whether this is recognised now, later or not at all. |
| `classification_binding.rs` | Asks Accounting which purpose each part serves (ADR-018). |
| `tax_treatment_binding.rs` | Asks Taxation which tax applies, given the date and the Book's registrations. |
| `accounting_instruction.rs` | What Accounting prepared, held for review when the Book asks for review. |
| `transaction_completion.rs` | Done when the entry has a receipt and any document is linked to it. |
| `correction_coordination.rs` | "I recorded this wrongly": reverse and record again, linking the three entries. |
| `reversal_coordination.rs` | "This never happened": reverse, with the reason and who said so. |

Each `mod.rs` in this folder declares its files and holds no logic. Names of types and functions are provisional.

### Do not create these

The master names them, but another file does the job. Building both would give two owners for one thing.

| Named in the master | Use instead |
| --- | --- |
| `posting_coordination.rs` | [`src/financial/ledger/posting_coordination.rs`](../ledger/mod.rs.md) |
| `commitment_receipt.rs` | [`src/transactions/financial/financial_receipt.rs`](../../transactions/mod.rs.md) |

## Rules

- When a setting is missing, the answer names the setting. No default account, rate or tax is guessed.
- The person is told in ordinary words what was recorded. Debits and credits are available but not required reading.
- A correction keeps the original visible.

## Errors

`PolicyMissing(setting)`, `EventNotRecognised`, `PeriodClosed(period)`.

## Acceptance (NotRun)

| Id | Case | Expected |
| --- | --- | --- |
| REC-01 | "Paid 40.00 for fuel, cash" | One balanced entry, one receipt |
| REC-02 | Same submission after a lost connection | Same entry returned; no second one |
| REC-03 | Book has no tax setting, tax applies | `PolicyMissing`; nothing posted |
| REC-04 | Wrong amount corrected | Original, reversal and replacement, linked |
| REC-05 | Date in a closed month | `PeriodClosed`, naming the way to reopen |

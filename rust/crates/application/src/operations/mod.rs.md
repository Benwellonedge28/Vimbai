# Operations: `src/operations`

Design only. No Rust file named here exists and every test is **NotRun**. This one page specifies every file in the folder. Governed by [the master design](../../APPLICATION-DESIGN.md).

## Purpose and scope

The saved record of an operation, and the outcome type the whole crate shares.

## Files

| File | What it does |
| --- | --- |
| `operation.rs` | `Operation`: id, reference, scope, input hash, state, times, outcome. Stored through the persistence port. |
| `operation_status.rs` | What a caller may see when asking: state, progress and what it waits for. |
| `operation_outcome.rs` | `OperationOutcome`: `Completed(receipts)`, `NoWork(reason)`, `AlreadyDone(original)`, `Pending(waiting_for)`, `Rejected(reason)`, `PartiallyCompleted(done, remaining)`, `Uncertain(what)`. |
| `operation_receipt.rs` | Proof that the operation finished: outcome, evidence references and recorded time. Refers to a `FinancialReceipt`; does not replace it. |
| `operation_failure.rs` | A failure with its error class from `error.rs` and the step that raised it. |
| `operation_progress.rs` | Steps or items finished out of how many, when that is known. "Unknown total" is allowed. |
| `operation_completion.rs` | Writes the final outcome once. A second write must be identical or it is refused. |
| `operation_evidence.rs` | References that support the outcome. Never the sensitive content itself. |

Each `mod.rs` in this folder declares its files and holds no logic. Names of types and functions are provisional.

## Rules

- `NoWork` and `AlreadyDone` are not failures. A Book with no assets has nothing to depreciate, and that is a good answer (ADR-016).
- `Completed` and "the customer received the document" are different facts. Delivery is reported beside the outcome.
- The input is stored as a hash. The input itself stays with its owner.
- Automation Hands has finer outcomes in its own `outcomes/` folder. Its `outcome_mapping.rs` maps each to one of the seven here.

## Errors

`OperationNotFound`, `OutcomeAlreadyFinal`.

## Acceptance (NotRun)

| Id | Case | Expected |
| --- | --- | --- |
| OPR-01 | Asked about someone else's operation | `OperationNotFound` |
| OPR-02 | Second, different outcome written | `OutcomeAlreadyFinal`; first kept |
| OPR-03 | Posted, email failed | `Completed`, with delivery reported as failed |
| OPR-04 | No assets held | `NoWork` with the reason |

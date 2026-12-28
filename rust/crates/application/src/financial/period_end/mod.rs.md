# Period end: `src/financial/period_end`

Design only. No Rust file named here exists and every test is **NotRun**. This one page specifies every file in the folder. Governed by [the master design](../../../APPLICATION-DESIGN.md).

## Purpose and scope

Locking a month or a year once its work is done. The owner is `domains/accounting`: `periods.rs` and `year_end_close.rs`. Reports never wait for this (ADR-013).

What `_binding`, `_observation`, `_coordination` and `_completion` mean in a file name is defined once, in [Use cases](../../use_cases/mod.rs.md).

## Files

| File | What it does |
| --- | --- |
| `period_end_operation.rs` | The use case: prepare, adjust, check, close. |
| `period_end_context.rs` | Book, period and the day the close is dated. |
| `period_end_plan.rs` | The steps that apply to this Book, as an orchestration plan. |
| `period_end_requirements.rs` | What the Book requires before closing. A Book without assets needs no depreciation. |
| `preparation/calendar_resolution.rs` | The period's first and last day from the Book's calendar. |
| `preparation/applicable_operations.rs` | Which adjustments apply, and why each other one does not. |
| `preparation/prerequisite_snapshot.rs` | What was true when preparation began, to compare with at closing. |
| `adjustments/depreciation_binding.rs` | Calls `assets/depreciation.rs`. |
| `adjustments/amortisation_binding.rs` | Calls `assets/amortisation.rs`. |
| `adjustments/accrual_binding.rs` | Records and reverses the accruals that are due. |
| `adjustments/prepayment_binding.rs` | Releases the period's share. |
| `adjustments/valuation_binding.rs` | Restates foreign balances, through `fx_revaluation.rs`. |
| `adjustments/impairment_binding.rs` | Impairment, when evidence was given. |
| `verification/adjustment_completion.rs` | Every applicable adjustment is `Completed`, `NoWork` or `AlreadyDone`. |
| `verification/reconciliation_binding.rs` | Bank and control accounts agree, if the Book requires it. |
| `verification/outstanding_operation_binding.rs` | Operations for the period still pending or uncertain. |
| `verification/close_eligibility_binding.rs` | Asks Accounting whether the period may close, and passes on its reason. |
| `closing/close_period.rs` | Closes through `close_period`. An already closed period answers `AlreadyDone`. |
| `closing/closing_receipt.rs` | Accounting's record of the close. |
| `closing/closing_recovery.rs` | After an interruption, asks whether the period is closed before trying again. |
| `reopening/reopen_request.rs` | Which period, and why. A reason is required. |
| `reopening/reopen_authorization.rs` | Permission to reopen, asked separately from permission to close. |
| `reopening/reopen_binding.rs` | Reopens through `reopen_period`. |
| `reopening/reopen_evidence.rs` | Who, when, why, and what changed before it closed again. |

Each `mod.rs` in this folder declares its files and holds no logic. Names of types and functions are provisional.

## Rules

- Closing waits for adjustments. This is the correction the master asks for in section 74: until then two separate rules, "Charge depreciation every month" and "Close the month", fell due at the same instant with nothing that said which goes first. Corrected in the running code on 2026-12-26: the monthly rule posts the charge, and closing waits for it. The rules and tests are in `automation-hands/src/lib.rs.md`; keep them when this folder is built.
- An adjustment that is `Uncertain` keeps the period open, with the reason shown.
- Closing answers with what it waits for. It is a pending state, not a failure to be tried again and again.
- Reopening one month does not reopen later ones. Accounting decides whether a later closed month prevents it.

## Errors

`WaitingFor(list)`, `NotEligible(reason)`, `ReopenReasonRequired`.

## Acceptance (NotRun)

| Id | Case | Expected |
| --- | --- | --- |
| PND-01 | Both monthly rules start together, twenty times | Depreciation is always in the month that closed |
| PND-02 | Depreciation refused for one asset | Close waits, naming the asset |
| PND-03 | Crash after closing, before the answer | Resume finds it closed |
| PND-04 | Reopened without a reason | `ReopenReasonRequired` |
| PND-05 | Income statement asked for on the 12th | Answered; nothing waits for the close |

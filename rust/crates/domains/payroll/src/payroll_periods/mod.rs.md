# Payroll periods: `src/payroll_periods`

Not built. Every test is **NotRun**. This page specifies `mod.rs`, `aggregate.rs`, `registry.rs`, `opening.rs`, `status.rs` and `history.rs`. The other
files have their own pages. Governed by [the master design](../../PAYROLL-DESIGN.md), section 27.

## Purpose and scope

One stretch of time people are paid for, and whether more runs may still be opened in it. It is not an accounting month: Accounting closes its own
months and refuses a payroll dated in a closed one.

## Files

| File | What it does |
| --- | --- |
| `mod.rs` | Declares the files. No logic. |
| `aggregate.rs` | A period: its calendar, first and last day, cutoff, pay day and status. |
| `registry.rs` | Find the period for a date, and list a year. |
| `opening.rs` | Open the next period of a calendar. Asking twice answers the same period. |
| [`effective_range.rs`](effective_range.rs.md) | Which days belong to it. |
| [`cutoff.rs`](cutoff.rs.md) | What was known in time. |
| `status.rs` | `open`, `cut_off`, `finalised`, and the moves allowed between them. |
| [`finalisation.rs`](finalisation.rs.md) | No more regular runs. |
| [`reopening.rs`](reopening.rs.md) | Undo that, on purpose and with a reason. |
| `history.rs` | Each move: when, by whom, why. Nothing is overwritten. |

## Rules

- A period can be finalised only when every run in it is posted or cancelled.
- After it is finalised only a supplementary run may name it.
- Reopening a period does not reopen its runs. A posted run stays posted.
- The status is kept with a revision, moved the way `payroll_runs/revision.rs` moves a run.

## Errors

`PeriodNotOpen(status)`, `RunsStillOpen(list)`, `ReasonMissing`, `PeriodChanged`.

## Acceptance (NotRun)

| Id | Case | Expected |
| --- | --- | --- |
| PER-01 | Finalise November with one draft run | `RunsStillOpen`, naming it |
| PER-02 | Regular run in a finalised period | `PeriodNotOpen` |
| PER-03 | Supplementary run in a finalised period | Allowed |
| PER-04 | Two people finalise at once | One succeeds; the other is told it is done |

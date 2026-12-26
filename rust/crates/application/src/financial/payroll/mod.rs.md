# Payroll: `src/financial/payroll`

`payroll_commitment.rs` is built. The other files are design only and every test under Acceptance is **NotRun**. This one page specifies every file in the folder. Governed by [the master design](../../../APPLICATION-DESIGN.md).

## Purpose and scope

One pay run from gathering hours to paid staff. The owner is `domains/payroll`; the arithmetic is in `calculations/equity_payroll`.

What `_binding`, `_observation`, `_coordination` and `_completion` mean in a file name is defined once, in [Use cases](../../use_cases/mod.rs.md).

## As built, 2026-12-26

`payroll_commitment.rs` puts an approved [pay run](../../../../domains/payroll/src/payroll_runs/mod.rs.md) into the books as one journal entry dated on the last day
of its month. It works out nothing: it hands Payroll's totals to Accounting and writes the entry's id back on the run.

| Rule | Test |
| --- | --- |
| However often it is asked, one run is one entry | `an_approved_run_is_one_entry_however_often_it_is_posted` |
| Stopped after the journal and before the run was told, it is finished by asking again after two minutes | `a_posting_that_stopped_before_the_run_was_told_is_finished` |
| Refused by the books, the run goes back to approved | `a_run_the_books_refuse_can_be_tried_again` |
| A payroll typed by hand under the same name is not taken for this one | `a_payroll_of_the_same_name_with_other_figures_is_not_taken_for_this_one` |

Approval is bound to the run's revision, not yet to a hash of the figures.

## Files

| File | What it does |
| --- | --- |
| `payroll_preparation.rs` | Open a run for a group and a period. |
| `employment_reference_binding.rs` | Who is employed on which terms, on each day of the period. |
| `attendance_binding.rs` | Approved attendance. |
| `timesheet_binding.rs` | Approved hours. |
| `earnings_binding.rs` | Basic pay, overtime, allowances and bonuses. |
| `deductions_binding.rs` | Statutory, agreed and court-ordered. |
| `benefits_binding.rs` | Benefits, from `benefits.rs`. |
| `payroll_calculation_binding.rs` | Gross to net per person, from the owner. |
| `payroll_review.rs` | Differences from last time, shown to a reviewer. |
| `payroll_approval.rs` | Approval of these exact figures. |
| `payroll_commitment.rs` | Post the run as one journal. |
| `payslip_coordination.rs` | One payslip per person, visible to that person. |
| `statutory_liability_binding.rs` | Amounts owed to tax and social security bodies. |
| `payment_observation.rs` | Evidence that each person was paid. |
| `payroll_correction.rs` | Correct a committed run through a later one or a reversal. |
| `payroll_completion.rs` | Posted, payslips issued, statutory amounts recorded. Payment is shown per person. |

Each `mod.rs` in this folder declares its files and holds no logic. Names of types and functions are provisional.

## Rules

- Approval is of a hash of the figures. Any change after approval needs approval again.
- One person's problem holds that person, not the whole run, if the approver agrees to go on without them.
- Pay is among the most private data in a Book. Reports give totals unless the reader may see names.
- One person is never paid twice for one period by two runs, unless the second is marked as a correction.

## Errors

`ApprovalStale`, `EmployeeHeld(reason)`, `AlreadyInRun(run)`, `StatutoryTableMissing(date)`.

## Acceptance (NotRun)

| Id | Case | Expected |
| --- | --- | --- |
| PRL-01 | Hours changed after approval | `ApprovalStale` |
| PRL-02 | Joined on the 16th | Half a month on the owner's rule |
| PRL-03 | Two runs include one person for one month | `AlreadyInRun` |
| PRL-04 | One bank payment fails | Run stands; that person shown as unpaid |

# Pay runs: `src/payroll_runs`

Governed by [the master design](../../PAYROLL-DESIGN.md), section 29. This page specifies the whole folder. The first part describes running code; what is
not built yet is listed further down.

## Purpose and scope

One pay run: who is paid for a month, what is taken off, what each person takes home, and what it costs. Payroll owns the run until it is in the
books. Accounting owns the journal. The step between them is
[`payroll_commitment.rs`](../../../../application/src/financial/payroll/mod.rs.md) in the application layer, because a domain may not call another.

## As built, 2026-12-26

| File | What it does |
| --- | --- |
| `mod.rs` | Names the files. No logic. |
| `input_snapshot.rs` | Reads what the Book stated and refuses what cannot be true. |
| `worker_results.rs` | One person's payslip. |
| `totals.rs` | The run as the sum of its payslips. |
| `registry.rs` | Open a run, read one, list a month. |
| `revision.rs` | Change, approve, cancel, and the steps of posting. |

### What a run is stated as

| Field | Meaning |
| --- | --- |
| `period` | The month, `2026-11`. |
| `reference` | The person's own name for the run. One run per reference in a Book. |
| `run_type` | `regular`, or `supplementary` for a second payment in the same month. Left out, it is regular. |
| `for_everyone` | Items that apply to each person. |
| `people` | Each with a `name`, the `items` that are theirs alone, and a `person_id` when two people share a name. |

An item has a `name`, an `effect` (`earning`, `deduction` or `employer`), and an `amount` or a `percent`. A percentage is of gross pay, and `up_to`
limits how much of the pay it applies to. A deduction also says who it is `held_for`: `income_tax`, `social_security`, `pension`, `medical_aid` or
`other`.

### Addresses

| Address | What it does |
| --- | --- |
| `POST /accounting/pay-runs` | Open a run and work it out. |
| `GET /accounting/pay-runs?period=2026-11` | The month's runs, totals only. |
| `GET /accounting/pay-runs/{id}` | One run with its payslips. |
| `PUT /accounting/pay-runs/{id}` | State it again. Needs `revision`. |
| `POST /accounting/pay-runs/{id}/approve` | Approve these figures. Needs `revision`. |
| `POST /accounting/pay-runs/{id}/cancel` | Give the run up. Needs `revision`. |
| `POST /accounting/pay-runs/{id}/post` | Put it into the books. |

### Rules and where they are tested

| Rule | Test |
| --- | --- |
| No rate is built in. An item nobody stated is not taken off | `nothing_is_taken_off_that_was_not_stated` |
| Net is gross less deductions. The employer's part adds to the cost and never touches the pay | `a_payslip_adds_up_and_the_employers_part_does_not_touch_it` |
| A percentage stops at its ceiling | `a_percentage_stops_at_its_ceiling` |
| Deductions beyond the pay are refused, naming the person and both figures | `deductions_beyond_the_pay_are_refused_by_name` |
| Unreadable, negative, too fine or contradictory figures are refused, never read as nothing | `a_figure_that_cannot_be_right_is_refused` |
| The run is the sum of its rounded payslips, to the cent | `a_run_is_the_sum_of_its_payslips_to_the_cent` |
| A person's own item takes the place of the shared one, which is how somebody is made exempt | `a_persons_own_item_takes_the_place_of_the_shared_one` |
| Draft, approved, posting, posted. Nothing changes a posted run. Each earlier state is kept with who moved it | `a_run_goes_from_draft_to_posted_and_keeps_what_it_was` |
| Approval is of one revision. A change takes it away | `changing_an_approved_run_takes_the_approval_away` |
| One regular run per person per month | `nobody_is_paid_twice_for_a_month_unless_the_run_says_it_is_extra` |
| The same request twice opens one run | `the_same_request_twice_opens_one_run` |
| One caller posts at a time. After two minutes a stopped posting may be taken over | `a_posting_under_way_is_left_alone_until_it_has_clearly_stopped` |
| A list never shows names or pay | `a_list_says_what_a_month_cost_and_not_who_earns_what` |
| Runs go with the Book when the store moves | `a_run_goes_with_the_book_when_the_store_moves` |

### Errors

Problems with what was typed answer 422 with a sentence that names the person or item. A run that moved on, a name already used and a person already on
another run answer 409. A run in another Book answers 404.

### Limits today

- Two regular runs under different references, opened at the same instant, can both take the same person. The check reads first and writes after.
- The person who opened a run may approve it. Requiring two people belongs to Workflow and is not connected.
- A percentage is always of the whole gross. Taxable and pensionable pay are not kept apart yet (PAY-024), and tax bands are not worked out: the tax
  is stated.
- A run is one record holding all its payslips. Very large payrolls need the split the master design asks for.
- `person_id` is not checked against a staff list, because Human Resources has no code yet.
- The app's payroll screen still uses the older calculator. See [the register](../../../../../../docs/architecture/design-readiness-register.md).

## Where the master's other files are

The master lists 29 files here. These are done by the files above and are not created:

| Named file | Done by |
| --- | --- |
| `aggregate.rs`, `calculation_snapshot.rs` | the run record written by `registry.rs` |
| `identity.rs` | `open` in `registry.rs` |
| `run_type.rs` | `open` and `nobody_is_paid_twice` in `registry.rs` |
| `scope.rs` | `BookScope`, which every function takes |
| `commands/create.rs`, `commands/calculate.rs`, `lifecycle/draft.rs`, `lifecycle/calculation.rs` | `open` in `registry.rs` |
| `commands/recalculate.rs` | `change` in `revision.rs` |
| `commands/approve.rs`, `lifecycle/approval.rs` | `approve` in `revision.rs` |
| `commands/finalise.rs`, `lifecycle/finalisation.rs` | `posted` in `revision.rs` |
| `lifecycle/validation.rs` | `input_snapshot.rs` |
| `lifecycle/accounting_submission.rs` | `payroll_commitment.rs` in the application layer |

Not built yet, each with its own page:

| File | What it will add |
| --- | --- |
| `commands/submit.rs`, `lifecycle/review.rs` | A run sent to somebody else to check, with the differences from last month. |
| `commands/correct.rs` | A run that names the posted run it corrects and carries only the difference. |
| `lifecycle/reconciliation.rs` | The run against its journal and against evidence of payment. |

## Acceptance (NotRun)

| Id | Case | Expected |
| --- | --- | --- |
| RUN-01 | 24 hours at 10 are posted, then 26 are approved | The run stays 240. A correcting run carries 20 |
| RUN-02 | Two requests open runs for one person at the same instant | One is refused |
| RUN-03 | The person who opened a run approves it, in a Book that needs two people | Refused |

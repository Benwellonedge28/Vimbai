# Payroll cycles: `src/payroll_cycles`

Not built, apart from the difference between a regular and a supplementary run, which is in [`payroll_runs`](../payroll_runs/mod.rs.md). Every test is
**NotRun**. This page specifies every file in the folder except `correction.rs` and `scheduling_contract.rs`, which have their own. Governed by
[the master design](../../PAYROLL-DESIGN.md), section 28.

## Purpose and scope

Why a run exists, and what that lets it do. Every kind uses the same run record and the same steps to the books. A file here holds only what is
different about its kind.

## Files

| File | What it does |
| --- | --- |
| `mod.rs` | The list of kinds. |
| `regular.rs` | The ordinary run of a period. One per person per period. |
| `supplementary.rs` | A further payment for a period already paid, such as a late bonus. |
| `off_cycle.rs` | A payment outside the calendar, dated when it is made. |
| `emergency.rs` | An off-cycle payment made before all its evidence is in. Lists what is missing and stays marked until it is supplied. |
| [`correction.rs`](correction.rs.md) | The difference between what was paid and what was due. |
| `termination.rs` | A last payment. Takes the final day from Human Resources; the amounts come from `termination_pay`. |
| `retrospective.rs` | One correction for each earlier period a change reaches, worked out on the rules of that period. |
| [`scheduling_contract.rs`](scheduling_contract.rs.md) | What a scheduler may start. |

## Rules

- A run says its kind when it is opened, and the kind never changes.
- Every kind needs approval. An emergency run is not an exception.
- Every kind except `regular` says in a sentence why it exists.
- A person whose last payment is posted is not put on a regular run for a later period.
- A schedule may open a draft. It never approves one.

## Errors

`KindNotAllowed(kind, period)`, `ReasonMissing`, `EvidenceOutstanding(list)`, `AlreadyLeft(person, date)`.

## Acceptance (NotRun)

| Id | Case | Expected |
| --- | --- | --- |
| CYC-01 | Bonus after November's run is posted | A supplementary run for November |
| CYC-02 | A raise from 1 September is agreed in November, after September and October were paid | Two corrections, one per month |
| CYC-03 | Emergency run with no approval | Refused |
| CYC-04 | Regular run in January for someone whose last payment was in December | `AlreadyLeft` |

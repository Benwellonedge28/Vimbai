# Recovery: `src/recovery`

Design only. No Rust file named here exists and every test is **NotRun**. This one page specifies every file in the folder. Governed by [the master design](../../APPLICATION-DESIGN.md).

## Purpose and scope

What to do after a crash, a lost answer or a failed step. The rule above all others: find out what happened before doing anything.

## Files

| File | What it does |
| --- | --- |
| `recovery_context.rs` | The saved operation, its checkpoint and a fresh clock. |
| `recovery_plan.rs` | What is known, what is not, and the next safe step. |
| `recovery_requirement.rs` | What must be true before going on: the owner reachable, authority valid. |
| `recovery_outcome.rs` | Finished, still waiting, corrected, or needs a person. |
| `interruption/interrupted_operation.rs` | Stopped before the commitment point. |
| `interruption/incomplete_operation.rs` | Committed, with later steps left. |
| `interruption/uncertain_operation.rs` | Whether it committed is not known. |
| `resumption/checkpoint_resolution.rs` | Read the checkpoint and check it fits the plan. |
| `resumption/completed_step_resolution.rs` | Confirm finished steps with their owners. |
| `resumption/remaining_step_resolution.rs` | What is left, in order. |
| `resumption/authority_revalidation.rs` | Ask Security again. Permission may have ended. |
| `compensation/corrective_operation_binding.rs` | Runs the correction the use case declared, as an operation with its own id. |
| `compensation/reversal_binding.rs` | A reversing entry, through `financial/accounting`. |
| `compensation/compensation_verification.rs` | Checks the correction has its own receipt. |
| `verification/recovery_verification.rs` | Nothing happened twice. |
| `verification/final_outcome_verification.rs` | The final outcome is supported by evidence. |

Each `mod.rs` in this folder declares its files and holds no logic. Names of types and functions are provisional.

## Rules

- Uncertain: ask with the original id. Committed: finish the rest. Not committed: may run again. No answer: wait and ask later.
- The original id is always used. A new id would make a second payment look like a new one.
- When authority has ended, what is committed stays, the rest does not run, and a person is told.
- Waiting has a limit set by the deployment. After that it goes to a person. It never turns into "failed" by itself.

## Errors

`OwnerUnreachable`, `AuthorityEnded`, `NeedsPerson(reason)`.

## Acceptance (NotRun)

| Id | Case | Expected |
| --- | --- | --- |
| RCY-01 | Crash after commit | Finished with one entry |
| RCY-02 | Ledger unreachable for an hour | Still uncertain; asked again later; nothing repeated |
| RCY-03 | Person removed while it waited | Committed part stands; the rest stopped and reported |
| RCY-04 | Recovery itself crashes | The next one carries on safely |

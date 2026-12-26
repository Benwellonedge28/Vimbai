# Execution: `src/execution`

Design only. No Rust file named here exists and every test is **NotRun**. This one page specifies every file in the folder. Governed by [the master design](../../APPLICATION-DESIGN.md).

## Purpose and scope

Where and when work runs: at once, in the background, or in batches. Runtime owns threads, queues and schedules; this folder states what the work needs.

## Files

| File | What it does |
| --- | --- |
| `executor.rs` | Chooses interactive or background from the descriptor and the caller's wish. |
| `execution_request.rs` | A planned operation with its deadline and priority. |
| `execution_result.rs` | The attempt's outcome with timing. |
| `interactive/immediate_execution.rs` | Runs while the caller waits, up to its deadline. |
| `interactive/interactive_outcome.rs` | If time runs out, `Pending` with the `OperationId` to ask about. Never a bare time-out. |
| `background/workload_submission.rs` | Gives the work to Runtime after the operation is saved, so a lost submission can be sent again. |
| `background/workload_reference.rs` | Runtime's own reference, kept beside the `OperationId`. |
| `background/workload_completion.rs` | Receives Runtime's report and checks it against the saved operation. |
| `batch/batch_operation.rs` | Many items under one id, each with its own derived id. |
| `batch/batch_partition.rs` | Splits items into groups by a stated key. The same input always gives the same groups. |
| `batch/batch_progress.rs` | Counts of done, already done, refused and remaining, saved after each group. |
| `batch/batch_outcome.rs` | Result for every item. `PartiallyCompleted` when some were refused. |
| `runtime_binding/execution_submission.rs` | The call to Runtime. |
| `runtime_binding/cancellation_binding.rs` | Passes a cancel request on, and reports whether it was in time. |
| `runtime_binding/deadline_binding.rs` | Turns a deadline into what Runtime expects. |
| `runtime_binding/execution_status.rs` | Reads Runtime's status. "Finished" there does not mean the business act succeeded. |

Each `mod.rs` in this folder declares its files and holds no logic. Names of types and functions are provisional.

### Do not create these

The master names them, but another file does the job. Building both would give two owners for one thing.

| Named in the master | Use instead |
| --- | --- |
| `execution_plan.rs` | [`src/orchestration/planning/execution_plan.rs`](../orchestration/mod.rs.md) |

## Rules

- `platform/runtime` has no code. Until it does, background work runs in `apps/worker`, which claims due rules today, through the same port.
- One refused item does not stop a batch, unless the use case says the items stand or fall together. Depreciation already works this way.
- Cancelling stops what has not started. It never removes what has been committed.

## Errors

`DeadlinePassed`, `SubmissionFailed`, `AlreadyCommitted` (cancel came too late).

## Acceptance (NotRun)

| Id | Case | Expected |
| --- | --- | --- |
| EXE-01 | Caller's time runs out while posting | `Pending`; the later question returns the real outcome |
| EXE-02 | 1,000 items, 3 refused | 997 done, 3 named, `PartiallyCompleted` |
| EXE-03 | Batch resumed after 400 | Items 401 onwards run; the first 400 are not repeated |
| EXE-04 | Runtime says finished, no outcome saved | `Uncertain`, then resolved |

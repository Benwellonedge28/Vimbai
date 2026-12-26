# Concurrency: `src/concurrency`

Design only. No Rust file named here exists and every test is **NotRun**. This one page specifies every file in the folder. Governed by [the master design](../../APPLICATION-DESIGN.md).

## Purpose and scope

Two things happening to the same record at once. The database and the owners do the locking; this folder says what must not overlap.

## Files

| File | What it does |
| --- | --- |
| `concurrency_requirement.rs` | What an operation needs: nothing, an unchanged record, or to be alone. |
| `operation_conflict.rs` | Which two operations clash, and on what. |
| `concurrent_execution.rs` | Whether a set of operations may run together. |
| `optimistic/expected_revision.rs` | "Change it only if it is still revision 7." |
| `optimistic/revision_conflict.rs` | It is not. Says what changed, if the reader may see it. |
| `optimistic/retry_binding.rs` | Read again and try again, a limited number of times, for acts that allow it. |
| `coordination/resource_scope.rs` | What is claimed: this record, this period, this Book. |
| `coordination/operation_ordering.rs` | Claims are taken in one fixed order, so two operations cannot wait for each other for ever. |
| `coordination/exclusive_operation_binding.rs` | Alone for a period, such as closing a month. Held by the owner, with an end time. |
| `verification/conflict_verification.rs` | Test support: runs two at once, many times. |
| `verification/concurrent_outcome_verification.rs` | Checks the result is one that some order would have given. |

Each `mod.rs` in this folder declares its files and holds no logic. Names of types and functions are provisional.

### Do not create these

The master names them, but another file does the job. Building both would give two owners for one thing.

| Named in the master | Use instead |
| --- | --- |
| `coordination/dependency_barrier.rs` | [`src/coordination/sequencing/completion_barrier.rs`](../coordination/mod.rs.md) |

## Rules

- Checking and then writing is not protection. The comparison is made in the same write.
- Try again by itself only when the person's intention is still clear. "Add 10" can be; "set to 90" cannot.
- An exclusive claim ends by itself if its holder dies.

## Errors

`RevisionConflict(current)`, `Busy(until)`, `RetriesExhausted`.

## Acceptance (NotRun)

| Id | Case | Expected |
| --- | --- | --- |
| CCY-01 | Two edits of one customer | Second gets `RevisionConflict` |
| CCY-02 | Posting while its month is closing | In the month before it closes, or refused; never lost |
| CCY-03 | Two transfers in opposite directions | Both finish |
| CCY-04 | Holder of a claim crashes | Claim ends; work continues |

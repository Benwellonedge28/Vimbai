# Operation lifecycle: `src/lifecycle`

Design only. No Rust file named here exists and every test is **NotRun**. This one page specifies every file in the folder. Governed by [the master design](../../APPLICATION-DESIGN.md).

## Purpose and scope

The states an operation passes through and the moves allowed between them.

## Files

| File | What it does |
| --- | --- |
| `operation_state.rs` | `Received`, `Accepted`, `Prepared`, `Running`, `Waiting`, `Committed`, `Completed`, `Rejected`, `Cancelled`, `Failed`, `Uncertain`. |
| `operation_transition.rs` | The table below, as one function. Anything not in the table is refused. |
| `operation_lifecycle.rs` | Applies a transition and saves it, comparing the state that was read. |
| `acceptance.rs` | Received to Accepted: valid, permitted, not a repeat. From here the id is remembered. |
| `preparation.rs` | Accepted to Prepared: plan frozen and saved. |
| `execution.rs` | Prepared to Running, and Running to Waiting and back. |
| `commitment.rs` | Running to Committed: the commitment point has a verified receipt. |
| `completion.rs` | Committed or Running to Completed. |
| `cancellation.rs` | To Cancelled, from any state before Committed. |
| `failure.rs` | To Failed when nothing took effect; to Uncertain when that is not known. |
| `recovery.rs` | Uncertain to Committed or Failed, only with evidence from the owner. |

Each `mod.rs` in this folder declares its files and holds no logic. Names of types and functions are provisional.

## Rules

| From | May go to |
| --- | --- |
| Received | Accepted, Rejected |
| Accepted | Prepared, Rejected, Cancelled |
| Prepared | Running, Cancelled |
| Running | Waiting, Committed, Completed, Failed, Uncertain, Cancelled |
| Waiting | Running, Cancelled, Rejected |
| Uncertain | Committed, Failed |
| Committed | Completed |

- `Completed`, `Rejected`, `Cancelled` and `Failed` are final.
- An operation that posts must pass through `Committed`. One that does not goes from `Running` to `Completed`.
- A committed operation can still be waiting to deliver a document. It stays `Committed` until that ends one way or the other.

## Errors

`TransitionNotAllowed(from, to)`, `StateChanged`.

## Acceptance (NotRun)

| Id | Case | Expected |
| --- | --- | --- |
| LIF-01 | Cancel a committed operation | `TransitionNotAllowed` |
| LIF-02 | Posting operation goes from Running to Completed | `TransitionNotAllowed` |
| LIF-03 | Two writers move the same operation | One succeeds; the other gets `StateChanged` |
| LIF-04 | Uncertain to Failed without evidence | Refused |

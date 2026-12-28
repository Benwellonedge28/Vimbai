# Resources: `src/resources`

Design only. No Rust file named here exists and every test is **NotRun**. This one page specifies every file in the folder. Governed by [the master design](../../APPLICATION-DESIGN.md).

## Purpose and scope

Keeping within the memory, time and storage available, on a small phone or a large server.

## Files

| File | What it does |
| --- | --- |
| `operation_resource_profile.rs` | What a kind of operation normally uses, as measured. |
| `resource_requirement.rs` | What this one needs, from its size. |
| `resource_budget_binding.rs` | What the deployment allows, per operation and per organisation. |
| `workload_classification.rs` | Someone is waiting, or nobody is. |
| `bounded_processing.rs` | Works through a long list in pieces of fixed size. |
| `streaming_binding.rs` | Passes rows on as they come. |
| `backpressure_binding.rs` | Slows the sender when the receiver is behind. |
| `resource_exhaustion.rs` | Stops cleanly at a limit and saves progress. |

Each `mod.rs` in this folder declares its files and holds no logic. Names of types and functions are provisional.

### Do not create these

The master names them, but another file does the job. Building both would give two owners for one thing.

| Named in the master | Use instead |
| --- | --- |
| `batch_partitioning.rs` | [`src/execution/batch/batch_partition.rs`](../execution/mod.rs.md) |
| `cancellation_binding.rs` | [`src/execution/runtime_binding/cancellation_binding.rs`](../execution/mod.rs.md) |

## Rules

- Every limit is a setting with a safe default. None limits how many records a business may have.
- Reaching a limit gives "more to do", not a shorter answer that looks complete.
- One organisation's heavy work does not use up another's share.
- Someone waiting goes before background work, but background work always moves.

## Errors

`ResourceExhausted(which, progress)`, `QueueFull(retry_after)`.

## Acceptance (NotRun)

| Id | Case | Expected |
| --- | --- | --- |
| RES-01 | A million entries, small memory limit | Report finishes in steady memory |
| RES-02 | One organisation starts a huge import | Another's sale takes its usual time |
| RES-03 | Disk full half way | Stops; progress saved; resumes |

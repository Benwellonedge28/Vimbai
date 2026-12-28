# Benchmarks: `benches`

Design only. No Rust file named here exists and every test is **NotRun**. This one page specifies every file in the folder. Governed by [the master design](../APPLICATION-DESIGN.md).

## Purpose and scope

What is measured, and with what amount of data. No figure is published without the command, the machine and the commit that gave it.

## Files

| File | What it does |
| --- | --- |
| `operation_dispatch.rs` | Finding and calling a handler that does nothing, with 10 and 1,000 registered. |
| `command_execution.rs` | One command with one step, on stand-in ports. |
| `query_execution.rs` | One page of 100 from 1,000 and 1,000,000 records. |
| `calculation_delegation.rs` | The cost of the door itself: a calculator called directly and through it. |
| `operation_context.rs` | Building a verified context. |
| `orchestration_overhead.rs` | Plans of 1, 10 and 100 empty steps, with checkpoints saved. |
| `transaction_coordination.rs` | One atomic commit against the same work in saved steps. |
| `concurrent_operations.rs` | 1, 8 and 64 at once, on one Book and on separate Books. |
| `batch_processing.rs` | 10,000 items: time, and memory at its highest. |
| `document_processing.rs` | 100 documents, without the reading of pictures. |
| `automation_execution.rs` | 1,000 rules due at once. |
| `period_end_processing.rs` | Closing a month with 10, 1,000 and 100,000 entries. |
| `reporting_coordination.rs` | A trial balance over the same three sizes. |
| `recovery_processing.rs` | Restarting with 1,000 unfinished operations. |
| `resource_consumption.rs` | Highest memory for each kind of work above. |

## Rules

- Each checks its answer as well as its speed. A fast wrong answer is a failure.
- Data is made from a fixed seed, so two runs compare.
- Memory should stay level as the data grows, for everything that is streamed or batched.

## Errors

None.

## Acceptance (NotRun)

| Id | Case | Expected |
| --- | --- | --- |
| BEN-01 | Same commit, same machine, two runs | Results within the spread that is reported |
| BEN-02 | Ten times the items in `batch_processing.rs` | Highest memory about the same |

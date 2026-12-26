# Coordination: `src/coordination`

Design only. No Rust file named here exists and every test is **NotRun**. This one page specifies every file in the folder. Governed by [the master design](../../APPLICATION-DESIGN.md).

## Purpose and scope

What must happen before what, and how to put things right when a later step fails.

## Files

| File | What it does |
| --- | --- |
| `coordinator.rs` | Answers one question: given the results so far, which steps may run now? |
| `dependency_graph.rs` | The steps and their needs as a graph. Refuses a cycle and names the steps in it. |
| `prerequisite.rs` | A condition that must hold first, such as "November's depreciation is charged". Evaluates to `Met(evidence)`, `NotMet(what)` or `Unknown`. |
| `completion_condition.rs` | What must be true for the whole to count as done. |
| `operation_dependency.rs` | A need on a different operation, named by its `OperationId`. |
| `sequencing/ordered_operations.rs` | The order steps will run in. Ties are broken by declared order, so it is the same every time. |
| `sequencing/completion_barrier.rs` | Holds later steps until every earlier one has a final result. |
| `compensation/compensation_plan.rs` | For each step that can be put right: the operation that does so, and its input. |
| `compensation/compensation_binding.rs` | Ties a completed step to its correction, using the step's own receipt. |
| `compensation/compensation_outcome.rs` | What was corrected, what could not be, and what a person must do. |
| `verification/dependency_verification.rs` | Checks after the run that no step ran before what it needed. |
| `verification/completion_verification.rs` | Checks the completion condition against receipts, not against the steps' own claim to have finished. |

Each `mod.rs` in this folder declares its files and holds no logic. Names of types and functions are provisional.

### Do not create these

The master names them, but another file does the job. Building both would give two owners for one thing.

| Named in the master | Use instead |
| --- | --- |
| `sequencing/dependency_order.rs` | `src/coordination/dependency_graph.rs` |

## Rules

- `Unknown` is treated as not met. Waiting is safe; assuming is not.
- A committed journal is corrected by a reversing entry from Accounting. Nothing is ever deleted.
- Corrections run only when the use case declares them, and never undo something a person recorded unless a person asks (ADR-013, decision 5).
- A step without a correction is reported as standing. It is not described as undone.
- `domains/workflow/src/orchestration.rs` marks steps completed without calling anything. Do not reuse it here; it is kept for the records it already holds.

## Errors

`DependencyCycle(steps)`, `PrerequisiteNotMet(what)`, `CompensationFailed(step)`.

## Acceptance (NotRun)

| Id | Case | Expected |
| --- | --- | --- |
| COO-01 | A needs B, B needs A | `DependencyCycle` naming both; nothing runs |
| COO-02 | Depreciation unknown, closing waits on it | Closing stays pending |
| COO-03 | Step 3 fails; 1 has a correction, 2 has none | 1 corrected; 2 reported as standing |
| COO-04 | The correction itself fails | `CompensationFailed`; original and failure both kept |

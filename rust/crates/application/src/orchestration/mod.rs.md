# Orchestration: `src/orchestration`

Design only. No Rust file named here exists and every test is **NotRun**. This one page specifies every file in the folder. Governed by [the master design](../../APPLICATION-DESIGN.md).

## Purpose and scope

Runs a plan: works out the order, runs each step, saves progress, and ends with one honest outcome. This is the only executor of plans. Automation, workflows and interactive commands all use it.

## Files

| File | What it does |
| --- | --- |
| `orchestrator.rs` | `run(context, plan)` and `resume(OperationId)`. |
| `orchestration_plan.rs` | `Plan`: steps, what each needs, conditions, and the commitment point. Every other "plan" in this crate is this type. |
| `orchestration_step.rs` | One step: owner capability, input, a derived `OperationId`, whether repeating it is safe, and how to look up its result. |
| `orchestration_result.rs` | Each step's result in plan order, with the final outcome. |
| `planning/capability_resolution.rs` | Finds each step's capability before anything runs. One missing capability stops the whole plan at this point. |
| `planning/prerequisite_resolution.rs` | Evaluates the plan's prerequisites through `coordination/prerequisite.rs`. |
| `planning/execution_plan.rs` | Freezes the plan: resolved handlers, order and revisions. Saved before the first step runs. |
| `execution/step_execution.rs` | Runs one step: save "started", call the owner, save the result. |
| `execution/conditional_execution.rs` | Decides whether a conditional step applies and records the decision. |
| `execution/parallel_execution.rs` | Runs independent steps, up to the budget in `resources`. |
| `checkpoints/checkpoint.rs` | Saved progress: the plan's hash, and each step's state and result reference. |
| `checkpoints/checkpoint_binding.rs` | Writes a checkpoint through the persistence port, comparing the previous revision so two workers cannot both advance it. |
| `checkpoints/checkpoint_recovery.rs` | Reads a checkpoint back and refuses it if the plan hash differs. |
| `outcomes/completed.rs` | Rule: every required step succeeded and any posting has a receipt. |
| `outcomes/rejected.rs` | Rule: nothing took effect. |
| `outcomes/pending.rs` | Rule: waiting for a named approval, prerequisite or background job. |
| `outcomes/partially_completed.rs` | Rule: some steps took effect and the rest did not. Lists both. |
| `outcomes/uncertain.rs` | Rule: a step may have taken effect and its owner has not yet said. |

Each `mod.rs` in this folder declares its files and holds no logic. Names of types and functions are provisional.

### Do not create these

The master names them, but another file does the job. Building both would give two owners for one thing.

| Named in the master | Use instead |
| --- | --- |
| `planning/dependency_resolution.rs` | [`src/coordination/dependency_graph.rs`](../coordination/mod.rs.md) |
| `execution/completion_verification.rs` | [`src/coordination/verification/completion_verification.rs`](../coordination/mod.rs.md) |

## Rules

- "Started" is saved before the owner is called. After a crash, a step that is started without a result is `Uncertain`, never assumed failed.
- An uncertain step is looked up before anything is repeated. If it cannot be looked up, the operation waits; it does not guess.
- `PartiallyCompleted` and `Uncertain` are never shown as success or as plain failure.
- A step's `OperationId` is derived from the parent's id and the step's name, so a resumed plan asks each owner the same question again.

## Errors

`PlanInvalid`, `CheckpointConflict`, `PlanChanged`, `BudgetExhausted`.

## Acceptance (NotRun)

| Id | Case | Expected |
| --- | --- | --- |
| ORC-01 | Crash after the ledger commits, before the result is saved | Resume finds the commitment; one journal exists |
| ORC-02 | Two workers resume the same operation | One proceeds; the other gets `CheckpointConflict` |
| ORC-03 | Plan code changed between crash and resume | `PlanChanged`; needs a person |
| ORC-04 | Step 2 of 3 refused after step 1 took effect | `PartiallyCompleted` naming both |
| ORC-05 | Third step's capability missing | Refused before step 1 |

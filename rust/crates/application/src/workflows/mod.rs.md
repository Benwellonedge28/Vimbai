# Workflows: `src/workflows`

Design only. No Rust file named here exists and every test is **NotRun**. This one page specifies every file in the folder. Governed by [the master design](../../APPLICATION-DESIGN.md).

## Purpose and scope

Letting a workflow start, wait for and finish an application operation. Definitions and states belong to `domains/workflow`.

## Files

| File | What it does |
| --- | --- |
| `workflow_contract.rs` | The calls made on Workflow, and what it may call here. |
| `workflow_context.rs` | Which workflow and step this operation serves. |
| `workflow_operation_binding.rs` | A step names a registered operation and its input. |
| `workflow_instance_binding.rs` | Ties one running workflow to its operations. |
| `workflow_transition_binding.rs` | An outcome moves the workflow on. The mapping is declared, not guessed. |
| `workflow_prerequisite_binding.rs` | A step waits for something outside the workflow. |
| `workflow_approval_binding.rs` | Collects approvals and passes them on as evidence. |
| `workflow_completion_binding.rs` | The workflow is finished when its operations are. |
| `workflow_failure_binding.rs` | A refused step stops, takes another path or asks a person, as defined. |
| `workflow_recovery_binding.rs` | After a restart, asks each operation what happened before going on. |

Each `mod.rs` in this folder declares its files and holds no logic. Names of types and functions are provisional.

## Rules

- A step is done when its operation says so. `domains/workflow/src/orchestration.rs` marks steps done without calling anything; an answer from it is never accepted as an outcome.
- An approval belongs to one exact version of the thing approved.
- A workflow cannot give an operation more authority than the person or rule behind it has.
- `Uncertain` holds the workflow. It counts as neither success nor failure.

## Errors

`StepOperationUnknown`, `ApprovalStale`, `WorkflowChanged`.

## Acceptance (NotRun)

| Id | Case | Expected |
| --- | --- | --- |
| WFL-01 | Workflow record says completed, no operation exists | Not accepted as done |
| WFL-02 | Amount changed after the first of two approvals | Both needed again |
| WFL-03 | Restart during a posting step | One entry; the workflow continues |

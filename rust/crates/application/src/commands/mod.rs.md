# Commands: `src/commands`

Design only. No Rust file named here exists and every test is **NotRun**. This one page specifies every file in the folder. Governed by [the master design](../../APPLICATION-DESIGN.md).

## Purpose and scope

How a request to change something is taken in, checked, run and answered.

## Files

| File | What it does |
| --- | --- |
| `command.rs` | A typed command after its input has been read successfully. |
| `command_envelope.rs` | The command as received: reference, `OperationId`, input, effective time, expected revisions. |
| `command_handler.rs` | `CommandHandler` trait: declares a plan from a context and an input. It does not run the plan. |
| `command_dispatch.rs` | The fixed order: resolve, validate, check for a repeat, authorise, plan, run, record the outcome. |
| `command_validation.rs` | Shape and range checks that need no store. Business checks belong to the owner. |
| `command_execution.rs` | Hands the plan to `orchestration` and waits, or returns `Pending` when the work is in the background. |
| `command_rejection.rs` | Why a command was refused before any step ran, with the field at fault where there is one. |

Each `mod.rs` in this folder declares its files and holds no logic. Names of types and functions are provisional.

### Do not create these

The master names them, but another file does the job. Building both would give two owners for one thing.

| Named in the master | Use instead |
| --- | --- |
| `command_authorization.rs` | [`src/security/enforcement/command_enforcement.rs`](../security/mod.rs.md) |
| `command_outcome.rs` | [`src/operations/operation_outcome.rs`](../operations/mod.rs.md) |
| `command_receipt.rs` | [`src/operations/operation_receipt.rs`](../operations/mod.rs.md) |
| `command_recovery.rs` | [`src/recovery/recovery_plan.rs`](../recovery/mod.rs.md) |

## Rules

- The repeat check comes before authorisation of new work but after the caller is known, so one person cannot read another's outcome by guessing an id.
- A command refused before its plan starts leaves no record except the refusal.
- A handler never writes to another part's records, even though the store would let it. It calls the owner.

## Errors

`InvalidInput(field)`, `Rejected(reason)`, `ConflictingReplay`, and whatever the orchestrator reports.

## Acceptance (NotRun)

| Id | Case | Expected |
| --- | --- | --- |
| CMD-01 | Same command, same id, already completed | First outcome returned; no step runs |
| CMD-02 | Same id, different amount | `ConflictingReplay` |
| CMD-03 | Another person sends the same id | Treated as their own new operation; nothing of the first is shown |
| CMD-04 | Two fields wrong | Both named in one refusal |
| CMD-05 | Permission refused | No plan is made and no owner is called |

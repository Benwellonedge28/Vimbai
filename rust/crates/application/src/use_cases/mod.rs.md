# Use cases: `src/use_cases`

Design only. No Rust file named here exists and every test is **NotRun**. This one page specifies every file in the folder. Governed by [the master design](../../APPLICATION-DESIGN.md).

## Purpose and scope

What a complete piece of business is, and how the `financial`, `commercial`, `organisational` and `documents` folders are written. Read this page before any of those.

## Files

| File | What it does |
| --- | --- |
| `use_case.rs` | `UseCase` trait: `reference()`, `plan(context, input) -> Plan`, `completion(results) -> OperationOutcome`. |
| `use_case_descriptor.rs` | Builds the registry descriptor for a use case. |
| `use_case_handler.rs` | Lets any `UseCase` serve as a `CommandHandler`, so none writes its own dispatch. |
| `use_case_plan.rs` | Helpers for writing a plan: step, needs, runs-if. The plan type is `orchestration/orchestration_plan.rs`. |
| `use_case_verification.rs` | Test support: runs a use case against stand-in ports and checks each step, refusal and interruption. |
| `composition/sequential.rs` | Steps in order; a failure stops the rest. |
| `composition/conditional.rs` | A step that runs only when an earlier result says so. The reason it was skipped is recorded. |
| `composition/parallel.rs` | Independent steps at the same time. Results are put back in declared order. |
| `composition/dependent.rs` | A use case used as a step of another, under a child context and a derived `OperationId`. |
| `lifecycle/preparation.rs` | Read what is needed and record the revisions read. |
| `lifecycle/validation.rs` | Ask each owner whether its step would be accepted, where the owner offers that question. |
| `lifecycle/authorization.rs` | Ask Security about the whole act, before the first change. |
| `lifecycle/commitment.rs` | The point after which cancelling is no longer possible. Exactly one per plan that posts. |
| `lifecycle/completion.rs` | Apply the use case's completion rule to the results. |

Each `mod.rs` in this folder declares its files and holds no logic. Names of types and functions are provisional.

### Do not create these

The master names them, but another file does the job. Building both would give two owners for one thing.

| Named in the master | Use instead |
| --- | --- |
| `use_case_context.rs` | [`src/context/operation_context.rs`](../context/mod.rs.md) |
| `use_case_execution.rs` | [`src/orchestration/orchestrator.rs`](../orchestration/mod.rs.md) |
| `use_case_outcome.rs` | [`src/operations/operation_outcome.rs`](../operations/mod.rs.md) |

## Rules

Four kinds of file recur in the business folders. Their names say which they are, and these definitions are not repeated on each page.

- **`*_binding.rs`** connects to one fact or action that another part owns. It holds a reference and the revision read, confirms the scope matches, and maps the owner's errors. It contains no formula, no rule of its own and no copy of the owner's data.
- **`*_observation.rs`** records something that happened outside Vimbai, such as a payment made at a bank. It keeps the evidence and who reported it. It never makes the thing happen. Evidence is `Reported`, `Confirmed` or `Disputed`.
- **`*_coordination.rs`** is an ordered plan across two or more owners.
- **`*_completion.rs`** decides when the whole piece of business is finished, by checking the results required. It performs no step.
- Any other file is one use case, and the row beside it says what it achieves.
Three more rules hold in every business folder.

- A use case whose owner has no code answers `CapabilityUnavailable`. It is registered, listed as unavailable, and does not run.
- A step that posts goes through Accounting and then the ledger. No use case names an account; Accounting finds it by purpose (ADR-018).
- Something that differs between businesses is a setting in the Book, never a branch here (ADR-014).

## Errors

`StepRefused(owner, reason)`, `CapabilityUnavailable(owner)`, `PrerequisiteMissing(what)`.

## Acceptance (NotRun)

| Id | Case | Expected |
| --- | --- | --- |
| UC-01 | Middle step of three refused | First step's result kept and reported; third never called |
| UC-02 | Conditional step not needed | Outcome says skipped, and why |
| UC-03 | Two parallel steps finish in the opposite order | Same outcome as in declared order |
| UC-04 | Cancel arrives after the commitment point | Refused; the operation completes |
| UC-05 | Owner has no code | `CapabilityUnavailable` naming the owner |

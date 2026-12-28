# Automation: `src/automation`

Design only. No Rust file named here exists and every test is **NotRun**. This one page specifies every file in the folder. Governed by [the master design](../../APPLICATION-DESIGN.md).

## Purpose and scope

What this crate offers so that a rule can run an operation. The rules belong to `domains/automation`, the running of them to `automation-hands`, and the clock to the worker (ADR-016).

## Files

| File | What it does |
| --- | --- |
| `automation_contract.rs` | The one trait Automation Hands uses to reach use cases. |
| `automation_context.rs` | Builds an `OperationContext` for a rule instead of a person. |
| `automation_operation.rs` | Marks an operation as one that a rule may run. |
| `action_descriptor.rs` | The action's name and settings, as shown to someone building a rule. |
| `action_registration.rs` | Offers an operation as an action, from the registry. |
| `action_resolution.rs` | From action name to operation. Unknown names are refused with the list of known ones, as today. |
| `action_authorization.rs` | The rule's authority: its owner's, limited to what the rule was approved for. |
| `action_execution.rs` | Runs it through `commands`, the same way as for a person. |
| `occurrence_identity.rs` | The `OperationId` for one due time: made from rule, revision and due time, so trying again is the same act. |
| `scheduled_context.rs` | Due time and actual time, and which period the rule means by "last month". |
| `automation_recovery.rs` | On restart, look the occurrence up before running it. |

Each `mod.rs` in this folder declares its files and holds no logic. Names of types and functions are provisional.

### Do not create these

The master names them, but another file does the job. Building both would give two owners for one thing.

| Named in the master | Use instead |
| --- | --- |
| `action_outcome.rs` | [`src/operations/operation_outcome.rs`](../operations/mod.rs.md) |

## Rules

- One operation, two ways in. If the button and the rule could give different results, that is a fault.
- A rule whose owner lost access does not run, and says why.
- `post_depreciation` and `close_period` keep their names and settings. Rules already saved in Books use them.
- A missed occurrence runs late with its original due time. Several missed ones run in order.
- A rule never reverses something a person recorded (ADR-013, decision 5).

## Errors

`UnknownAction(known)`, `OwnerAccessEnded`, `ActionNotAllowedForRules`.

## Acceptance (NotRun)

| Id | Case | Expected |
| --- | --- | --- |
| ATM-01 | Two workers claim one occurrence | One effect |
| ATM-02 | Worker off for two months | October's then November's depreciation, each once |
| ATM-03 | Existing rule using `close_period` | Works unchanged |
| ATM-04 | Same act by button and by rule, same input | Same outcome and same entry content |

# Security: `src/security`

Design only. No Rust file named here exists and every test is **NotRun**. This one page specifies every file in the folder. Governed by [the master design](../../APPLICATION-DESIGN.md).

## Purpose and scope

Asking whether something is allowed, and doing what the answer demands. Policy, roles and cryptography belong to `domains/security` and `platform/access-control`.

## Files

| File | What it does |
| --- | --- |
| `security_contract.rs` | The question and answer types used with Security. |
| `security_context.rs` | Reads the verified context Security supplied. Never builds one. |
| `operation_authority.rs` | Permission for one operation, scope and input hash, until a time. |
| `security_decision_binding.rs` | Turns an answer into behaviour, by the table below. |
| `enforcement/command_enforcement.rs` | Before a command's plan is made. |
| `enforcement/query_enforcement.rs` | Before a query runs, and on each field before it is returned. |
| `enforcement/transaction_enforcement.rs` | Again, just before the commitment point. |
| `enforcement/workflow_enforcement.rs` | For a step in a workflow. |
| `enforcement/automation_enforcement.rs` | For a rule. |
| `obligations/obligation_binding.rs` | Conditions attached to a permission, and whether each was met. |
| `obligations/approval_binding.rs` | An approval is needed. `workflows` collects it. |
| `obligations/step_up_binding.rs` | A stronger sign-in is needed. `platform/identity` provides it. |
| `obligations/evidence_requirement.rs` | A document or reason is needed. |
| `delegation/delegated_authority_binding.rs` | Someone acts for another. Both names are kept. |
| `delegation/authority_expiration.rs` | It ended. |
| `delegation/authority_revocation.rs` | It was withdrawn. Takes effect at the next check. |
| `verification/authority_verification.rs` | The permission fits this exact operation. |
| `verification/security_context_verification.rs` | The context is genuine and current. |
| `verification/commitment_authority_verification.rs` | Permission still stood at the moment of commitment. Kept as evidence. |

Each `mod.rs` in this folder declares its files and holds no logic. Names of types and functions are provisional.

## Rules

| Answer | What happens |
| --- | --- |
| Permit | Run, after its conditions are met |
| Deny | Refuse |
| Approval required | `Pending`, waiting for approval |
| Step-up required | `Pending`, waiting for a stronger sign-in |
| Indeterminate | Refuse. Not knowing is not permission |
| Not applicable | Refuse, unless the policy set says how to combine |

- A condition this crate does not understand is a refusal.
- The first check does not replace the second. Permission may end while work waits.
- An approval changes who agreed. It never widens what is allowed.

## Errors

`Denied`, `ApprovalRequired`, `StepUpRequired`, `Indeterminate`, `ConditionNotMet(which)`.

## Acceptance (NotRun)

| Id | Case | Expected |
| --- | --- | --- |
| SEC-01 | Security cannot be reached | Refused; nothing runs |
| SEC-02 | Permission withdrawn between start and commit | Not committed |
| SEC-03 | Permission for 100.00 used for 1,000.00 | Refused; the input hash differs |
| SEC-04 | Unknown condition attached | Refused, naming it |

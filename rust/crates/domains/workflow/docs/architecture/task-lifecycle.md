# Workflow task lifecycle

**Proposed · NotRun.** Required by [Workflow master §83](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/workflow/WORKFLOW-DESIGN.md#L3225-L3250). A task tracks coordination in one scoped process instance. A user-visible task state is not an authoritative state change in Accounting, Ledger or an outside system.

Creation binds the process edition, input/evidence revision, tenant/Book and role eligibility; assignment and reassignment require current permission. Claim attaches a bounded attempt and exclusive generation where the operation requires one. Execution records dispatch separately from outcome. Completion requires a matching authorized result and exact task version. Cancellation before effect records an observed refusal or stop; after possible effect it marks the original attempt for resolution, not aborted. Reassignment cannot erase a past attempt, deadline decision or human approval.

Persist task history and minimal evidence. Calendar/deadline information must come from the applicable pinned policy or approved clock authority, not client display time. Timer, retry and escalation deliveries are idempotent requests; only the current task owner can advance state. No hidden default approval on expiry.

**Acceptance:** simulate reassignment while an old worker holds evidence, then attempt an old completion. The current owner rejects that completion and retains the history. Lose the external reply and verify that the UI shows unresolved rather than completed. An authorized operator may see task state without permission to see protected source data. These are design outcomes, not existing runtime guarantees.

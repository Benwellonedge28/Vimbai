# Workflow process token model

**Proposed · NotRun.** Named in [Workflow master §83](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/workflow/WORKFLOW-DESIGN.md#L3225-L3250).

A token represents the position of one process instance under a pinned process graph. Bind the instance, step, branch lineage, generation, definition edition, and tenant/Book scope. It is not an authentication credential, task lease, approval, or evidence that an external action occurred.

Advance a token only against its exact predecessor state using an authoritative update. A fork materializes the authorized branch set with unique stable identities. A join accepts each unique completed eligible branch once under the pinned join rule. Retry does not allocate a new branch identity. Preserve superseded ancestry and require explicit migration when the active process uses an older definition; never silently re-bind by matching step names.

A worker claim is temporary and does not advance the process. An expired claim or replay cannot publish a stale successor. If a branch may have caused an external effect, carry the original operation identity until the owning service confirms its disposition; do not join it as successful based on timeout or delivery.

**Acceptance:** pause two workers before competing for the same advance; one valid successor must win. Re-submit a branch result and verify no double-count at the join. Present a token with correct label but wrong graph edition or Book and refuse before dispatch. Preserve the existing record/approval paths; no new persisted encoding or capability is authorized.

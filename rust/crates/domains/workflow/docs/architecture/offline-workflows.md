# Offline workflow behavior

**Proposed · NotRun.** Named by [Workflow master §83](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/workflow/WORKFLOW-DESIGN.md#L3225-L3250). Preserve the existing offline functions without moving synchronization authority into Workflow.

An offline client may retain an authorized draft or queue an exact typed intent with identity, process revision, Book scope, evidence provenance and applicable admission conditions. Display “draft”, “queued locally”, “received”, and “verified outcome” distinctly. No offline capture implies approval, current permission, financial posting, or durable remote effect.

On reconnection, Offline Sync transfers scoped records; Workflow validates current process edition and predecessor, and the appropriate current owner evaluates entitlement and authority. Report stale or conflicting state without blindly replaying an irreversible operation. Retain original scoped identity for outcomes already possibly accepted. Where a task can legitimately be completed offline under a specifically approved profile, use its explicit authority and later reconciliation requirements; do not generalize that capability to other operations.

**Acceptance:** queue a task request, change the supported revision or revoke scope, then reconnect. Original draft state may remain locally accessible under qualified policy, but no new effect is authorized. Repeat an identical scoped transfer after response loss and compare owner receipts; replay is not a new task or a second settlement. Keep retention, storage and disclosure responsibilities with their existing owners.

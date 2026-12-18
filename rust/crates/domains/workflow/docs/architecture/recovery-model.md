# Workflow recovery model

**Design only; NotRun.** Named by [Workflow master §83](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/workflow/WORKFLOW-DESIGN.md#L3225-L3250) and constrained by its durable coordination and financial integrity requirements. Workflow state recovery is not authorization, data restore authority or a second durable financial engine.

A recovered process must retain the selected process/policy edition, mutable state at the authoritative durable cut, exact referenced inputs, stage, child operation identities and independent owner dispositions. Scheduler retries can recover work, not authorize a second mutation; result loss is not an abort. Authority and credentials must revalidate for any future effect.

| Interrupted stage | Reopening requirement |
|---|---|
| Before durable dispatch | Authoritative stage and effects confirm no attempt reached the owner. Resume only when the exact current command remains authorized. |
| Dispatch may have reached owner | Preserve original operation/Book identity and request digest and ask the governing owner for its durable disposition. Hold conflicting mutations until known. |
| Effect established, workflow update lost | Record the existing authoritative receipt exactly once by scope; no repeat effect. Reconstruct derived notifications separately. |
| Compensating action proposed | Obtain a new owner-approved correction request and authorization. A compensation is a new auditable effect, never deletion or in-place mutation of history. |
| Source cut or permission lost | Stop. Keep evidence fenced, redact diagnostics and reassess under the appropriate current owner. |

Restore and offline reconciliation may replay workflow evidence, not resurrect expired authority or retrieve another Book’s private data. The storage/recovery owner verifies its cut and integrity independently. Timeouts are observations, not proof of failure. A successful notification is not evidence a business action committed.

**Acceptance:** interrupt just before dispatch, just after possible owner effect, and after positive receipt before local status. The first can be admitted anew only with proof of no accepted effect; the middle preserves unresolved original identity; the third reaches the same terminal workflow observation without a duplicate payment or journal write. Qualify execution only on the actual target.

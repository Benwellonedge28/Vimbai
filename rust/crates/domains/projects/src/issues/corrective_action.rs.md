<!-- Projects corrective action contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the proposed `issues/corrective_action.rs` boundary inside Projects. Its corresponding implementation path is `src/issues/corrective_action.rs`.

# Does not own

This file does not own policy decisions from external authorities, Money arithmetic, Accounting recognition, Ledger posting, or other domains’ resource commitments. Keep observed, actioned and verified resolution states separate; no external publication or dispatch, physical control, protected operation, or financial effect.

# Invariants

Bind responsible actor, due time and expected evidence; distinguish completion from successful validation. Keep observed, actioned and verified resolution states separate.

# Integration

~~~text
scoped observations and resolution owners
   ↓
Projects corrective action contract
   ↓
Projects issue register
~~~

# Scalability

No semantic limit is imposed on valid Projects records. Use configurable operational work budgets, scoped pages or resumable batches; never turn a partial result into an authoritative complete one.

# Determinism

Keep injected time, applicable editions and source ordering stable across replay. When clocks tie, use authoritative revision ordering then stable IDs, not arrival order.

# Resource safety

Use safe Rust. Own bounded temporary allocations and release them on cancellation. Pause/resume with the original verified binding rather than snapshotting authority credentials.

# Errors

Model at least ResolutionUnverified / RevisionConflict. For unknown outcomes, retain the original operation identity and seek authoritative status rather than sending a new effect.

# Serialization

Use an explicit schema version and carry `issue_id, source_cut, revision, resolution_evidence` as applicable. Treat absent, withheld, zero and invalid values independently.

# Testing

**Proposed; NotRun.** Ten deliverables recorded, eight observed and six accepted; two corrective actions are complete without verification. Milestone and affected issues remain unresolved for the unaccepted portion. Verify the corrective action result tracks its own scoped evidence; an unavailable owner result stays unresolved.

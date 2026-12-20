<!-- Projects project manager reference contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the proposed `registry/project_manager_reference.rs` boundary inside Projects. Its corresponding implementation path is `src/registry/project_manager_reference.rs`.

# Does not own

This file does not own policy decisions from external authorities, Money arithmetic, Accounting recognition, Ledger posting, or other domains’ resource commitments. Uniqueness and stable identity follow scope, never labels; no actions or permissions are applied by this read model; no external dispatch, physical control, or financial effect.

# Invariants

Record manager appointment and dates; management title alone does not authorize protected commands. Uniqueness and stable identity follow scope, never labels.

# Integration

~~~text
authorized Projects registration commands
   ↓
Projects project manager reference contract
   ↓
Projects register and membership read side
~~~

# Scalability

No semantic limit is imposed on valid Projects records. Use configurable operational work budgets, scoped pages or resumable batches; never turn a partial result into an authoritative complete one.

# Determinism

Keep injected time, applicable editions and source ordering stable across replay. When clocks tie, use authoritative revision ordering then stable IDs, not arrival order.

# Resource safety

Use safe Rust. Own bounded temporary allocations and release them on cancellation. Pause/resume with the original verified binding rather than snapshotting authority credentials.

# Errors

Model at least IdentityCollision / RevisionConflict. For unknown outcomes, retain the original operation identity and seek authoritative status rather than sending a new effect.

# Serialization

Use an explicit schema version and carry `scope, project_id, external_ref, revision, operation_id` as applicable. Treat absent, withheld, zero and invalid values independently.

# Testing

**Proposed; NotRun.** Replay two registrations with same scope and key and a different payload in one retry. Commit once and report payload conflict for the altered replay; same display name in another Book stays independent. Verify the project manager reference result tracks its own scoped evidence; an unavailable owner result stays unresolved.

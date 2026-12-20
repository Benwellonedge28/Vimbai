<!-- Project numbering; planned design only, no implementation claimed. -->

# Ownership

This file owns the proposed `registry/project_numbering.rs` boundary inside Projects. The pinned owner design declares `src/registry/project_numbering.rs` at line 628.

# Does not own

This file does not own policy decisions from external authorities, Money arithmetic, Accounting recognition, Ledger posting, or other domains’ resource commitments. Uniqueness and stable identity follow scope, never labels.

# Invariants

Displayed project number is scoped and cannot substitute for internal identity when historical labels are repeated. Reserve display sequence atomically per configured namespace; stable entity ID survives renumbering. Uniqueness and stable identity follow scope, never labels.

# Integration

~~~text
authorized Projects registration commands
   ↓
Project numbering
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

**Proposed; NotRun.** Archived integration scenario: NotRun. Replay two registrations with same scope and key and a different payload in one retry. Commit once and report payload conflict for the altered replay; same display name in another Book stays independent. Isolated module check: Projects in separate tenants both display 007. Lookup by exact scoped identity returns one licensed record; re-encoding the display number retains its label without merging records.

<!-- Duplicate Detection; planned design only, no implementation claimed. -->

# Ownership

This file owns the proposed `registry/duplicate_detection.rs` boundary inside Projects. Its corresponding implementation path is `src/registry/duplicate_detection.rs`. The planned target `src/registry/duplicate_detection.rs` is declared in its pinned owner design, line 638.

# Does not own

This file does not own policy decisions from external authorities, Money arithmetic, Accounting recognition, Ledger posting, or other domains’ resource commitments. Uniqueness and stable identity follow scope, never labels.

# Invariants

Identify duplicate registrations by owner scope and stable identity, not normalized display name. Uniqueness and stable identity follow scope, never labels.

# Integration

~~~text
authorized Projects registration commands
   ↓
Duplicate Detection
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

**Proposed; NotRun.** Original suite case: Replay two registrations with same scope and key and a different payload in one retry. Commit once and report payload conflict for the altered replay; same display name in another Book stays independent. Isolate this module with one fixture that satisfies its rule and one changing only the governed fact. Require this module-specific result: Identify duplicate registrations by owner scope and stable identity, not normalized display name.

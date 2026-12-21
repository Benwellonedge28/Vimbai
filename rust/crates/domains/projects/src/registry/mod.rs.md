# Ownership

This file owns the proposed `registry/mod.rs` boundary inside Projects. Its corresponding implementation path is `src/registry/mod.rs`.


Exact planned placement: [pinned master](../../PROJECTS-DESIGN.md) at source line 625; this is a design contract, not a source implementation or execution assertion.

# Does not own

This file does not own policy decisions from external authorities, Money arithmetic, Accounting recognition, Ledger posting, or other domains’ resource commitments. Uniqueness and stable identity follow scope, never labels.

# Invariants

Expose registry creation and lookup without becoming owner of transfers or port authority. Uniqueness and stable identity follow scope, never labels.

Reconciliation rule: Stable registry identity is independent from project labels, while aliases may refer only to their original project IDs. Explicit child contracts: `archival_reference.rs`, `department_reference.rs`, `duplicate_detection.rs`, `external_identifier.rs`, `parent_project_reference.rs`, `portfolio_membership.rs`, `programme_membership.rs`, `project_classification.rs`, `project_manager_reference.rs`, `project_numbering.rs`, `project_owner_reference.rs`, `project_register.rs`, `reconciliation.rs`, `registration.rs`, `sponsor_reference.rs`.

# Integration

```text
authorized Projects registration commands
   ↓
registry/mod.rs
   ↓
Projects register and membership read side
```

Verify the owning scoped ID and edition before evaluating this boundary; preserve existing callers and wire contracts.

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

File-specific acceptance (NotRun): Given projects P1 and P2 both titled Renovation, lookup returns two separate IDs and never collapses their histories.

See [R09](../../PROJECTS-FOUNDATIONS-AND-CUTOVER-ACCEPTANCE-116.md#r09). Status: **NotRun**. Assert the invariant above on a qualified fixture and its nearest rejected counterpart, with no work applied outside this boundary.

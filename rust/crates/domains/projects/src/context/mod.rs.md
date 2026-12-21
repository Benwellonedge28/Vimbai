# Ownership

This file owns the proposed `context/mod.rs` boundary inside Projects. Its corresponding implementation path is `src/context/mod.rs`.

Exact planned location: [pinned master](../../PROJECTS-DESIGN.md) line 600; design only, not implementation or execution evidence.

# Does not own

This file does not own policy decisions from external authorities, Money arithmetic, Accounting recognition, Ledger posting, or other domains’ resource commitments. Resolve scope using authoritative references, not the potentially untrusted payload object.

# Invariants

Expose scoped and versioned command context, not a global mutable context. Resolve scope using authoritative references, not the potentially untrusted payload object.

Reconciliation rule: Project context descriptor binds stable project ID and source snapshot rather than choosing by display label. Exact direct child contracts: `actor_reference.rs`, `book_scope.rs`, `department_reference.rs`, `jurisdiction_reference.rs`, `location_reference.rs`, `organisation_reference.rs`, `policy_snapshot.rs`, `project_authority.rs`, `project_context.rs`, `reference_data_snapshot.rs`, `temporal_context.rs`, `validation.rs`.

# Integration

```text
verified Book, Identity and Access Control inputs
   ↓
context/mod.rs
   ↓
Projects command and scoped query handlers
```

Verify the owning scoped ID and edition before evaluating this boundary; preserve existing callers and wire contracts.

# Scalability

No semantic limit is imposed on valid Projects records. Use configurable operational work budgets, scoped pages or resumable batches; never turn a partial result into an authoritative complete one.

# Determinism

Keep injected time, applicable editions and source ordering stable across replay. When clocks tie, use authoritative revision ordering then stable IDs, not arrival order.

# Resource safety

Use safe Rust. Own bounded temporary allocations and release them on cancellation. Pause/resume with the original verified binding rather than snapshotting authority credentials.

# Errors

Model at least ScopeMismatch / AuthorityUnavailable. For unknown outcomes, retain the original operation identity and seek authoritative status rather than sending a new effect.

# Serialization

Use an explicit schema version and carry `actor_ref, tenant_id, book_id, project_id, effective_at, policy_revision` as applicable. Treat absent, withheld, zero and invalid values independently.

# Testing

File-specific proposed acceptance (NotRun): Two projects share label Annual with IDs P1/P2; P1 context remains distinct.

See [R04](../../PROJECTS-FOUNDATIONS-AND-CUTOVER-ACCEPTANCE-116.md#r04). Status: **NotRun**. Assert the invariant above on a qualified fixture and its nearest rejected counterpart, with no work applied outside this boundary.

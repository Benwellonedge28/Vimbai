# Ownership

This file owns accountability module boundary for Departmental `accountability`. Planned Rust target: `src/accountability/mod.rs`. This is a design contract, not an existing callable interface.

# Does not own

This file does not own Book or tenancy membership, legal qualification, funds custody, accounting recognition, ledger posting, or the mutable records maintained by an external owner.

# Invariants

Export stable approved interfaces for `accountability_assignment.rs`, `accountability_evidence.rs`, `accountability_history.rs`, `accountability_review.rs`, `accountable_manager.rs`, `controllable_measure.rs`, `responsibility_exception.rs`, `responsibility_scope.rs`, `shared_responsibility.rs`, `uncontrollable_measure.rs`, `verification.rs`. Module registration must neither create records nor choose defaults for missing authorities. Treat requested, planned, owner-accepted and evidenced actual outcomes as distinct. Authority assigned for one purpose, action and effective version cannot confer unrelated rights. Every match and write stays within authorized tenant, Book and organizational scope.

# Integration

```text
qualified governance and assignment evidence
   ↓
accountability module boundary
   ↓
management review and approved reporting
```

# Scalability

No semantic limit is imposed on valid Departmental records. Page or stream at a pinned snapshot within caller policy budgets; incomplete results carry continuation or explicit coverage.

# Determinism

Pin input revisions and effective instants; order by actionable role and approved scope revision. Do not use runtime wall-clock order as a business revision. Preserve historical editions after correction.

# Resource safety

Use safe Rust and checked arithmetic. Bound temporary buffers and locks; never hold a write lock through external work. Cancel at durable boundaries, and reconcile already-dispatched requests by original scoped ID.

# Errors

Distinguish InvalidInput, ScopeDenied, StaleRevision, Conflict, Unsupported and OutcomeUnknown. Surface qualified rejections separately from absent evidence or disconnected providers; report no confirmed effect until its owner receipt is known.

# Serialization

Use versioned serialization for role, policy, scope, dates and review state. Carry exact quantities and explicit units, UTC instants with origin timezone where relevant, and stable IDs without lossy normalization. Preserve unknown separately from zero and absent.

# Testing

See [D134-D](../../DEPARTMENTAL-STRUCTURE-AND-AUTHORITY-ACCEPTANCE-134.md#d134-d) (NotRun). In isolation, instantiate the boundary against a capability-limited in-memory port and prove importing or registering it performs no domain write.

## Module-specific acceptance gate

The [pinned owning layout](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/departmental/DEPARTMENTAL-DESIGN.md#L2018) declares this planned module, not an active implementation. Extend [D134-D](../../DEPARTMENTAL-STRUCTURE-AND-AUTHORITY-ACCEPTANCE-134.md#d134-d) using isolated synthetic fixtures only.

Separate who proposed and accepted a delegated assignment with exact expiry. Historic appointment stays available without qualifying current acceptance.

**NotRun.** Freeze inputs and capture the exact observable outcome, including unchanged related owner state.

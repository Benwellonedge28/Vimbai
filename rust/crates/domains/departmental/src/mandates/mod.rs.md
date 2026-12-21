# Ownership

This file owns mandates module boundary for Departmental `mandates`. Planned Rust target: `src/mandates/mod.rs`. This is a design contract, not an existing callable interface.

# Does not own

This file does not own Book or tenancy membership, legal qualification, funds custody, accounting recognition, ledger posting, or the mutable records maintained by an external owner.

# Invariants

Export stable approved interfaces for `department_mandate.rs`, `functional_scope.rs`, `institutional_purpose.rs`, `mandate_activation.rs`, `mandate_approval.rs`, `mandate_revision.rs`, `operational_scope.rs`, `prohibited_activity.rs`, `responsibility_definition.rs`, `service_obligation.rs`, `verification.rs`. Module registration must neither create records nor choose defaults for missing authorities. Treat requested, planned, owner-accepted and evidenced actual outcomes as distinct. Authority assigned for one purpose, action and effective version cannot confer unrelated rights. Every match and write stays within authorized tenant, Book and organizational scope.

# Integration

```text
approved decision and purpose references
   ↓
mandates module boundary
   ↓
Departmental and scope-aware readers
```

# Scalability

No semantic limit is imposed on valid Departmental records. Page or stream at a pinned snapshot within caller policy budgets; incomplete results carry continuation or explicit coverage.

# Determinism

Pin input revisions and effective instants; order by mandate revision and qualified outcome. Do not use runtime wall-clock order as a business revision. Preserve historical editions after correction.

# Resource safety

Use safe Rust and checked arithmetic. Bound temporary buffers and locks; never hold a write lock through external work. Cancel at durable boundaries, and reconcile already-dispatched requests by original scoped ID.

# Errors

Distinguish InvalidInput, ScopeDenied, StaleRevision, Conflict, Unsupported and OutcomeUnknown. Surface qualified rejections separately from absent evidence or disconnected providers; report no confirmed effect until its owner receipt is known.

# Serialization

Use versioned serialization for mandate ID and effective edition, scope and authority. Carry exact quantities and explicit units, UTC instants with origin timezone where relevant, and stable IDs without lossy normalization. Preserve unknown separately from zero and absent.

# Testing

See [D134-D](../../DEPARTMENTAL-STRUCTURE-AND-AUTHORITY-ACCEPTANCE-134.md#d134-d) (NotRun). In isolation, instantiate the boundary against a capability-limited in-memory port and prove importing or registering it performs no domain write.

## Module-specific acceptance gate

The [pinned owning layout](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/departmental/DEPARTMENTAL-DESIGN.md#L782) declares this planned module, not an active implementation. Extend [D134-D](../../DEPARTMENTAL-STRUCTURE-AND-AUTHORITY-ACCEPTANCE-134.md#d134-d) using isolated synthetic fixtures only.

A fixture mandate has a closed effective window. Request after end fails eligibility while earlier authorized evidence remains unchanged.

**NotRun.** Freeze inputs and capture the exact observable outcome, including unchanged related owner state.

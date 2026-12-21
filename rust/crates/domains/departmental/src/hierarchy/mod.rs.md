# Ownership

This file owns mod for Departmental `hierarchy`. Planned Rust target: `src/hierarchy/mod.rs`. This is a design contract, not an existing callable interface.

# Does not own

This file does not own Book or tenancy membership, legal qualification, funds custody, accounting recognition, ledger posting, or the mutable records maintained by an external owner.

# Invariants

Expose approved hierarchy and typed structure reads with effective dated relationships and explicit cycle checks. Treat requested, planned, owner-accepted and evidenced actual outcomes as distinct. Authority assigned for one purpose, action and effective version cannot confer unrelated rights. Every match and write stays within authorized tenant, Book and organizational scope.

# Integration

```text
approved effective-dated typed relationships
   ↓
mod
   ↓
organization reporting and supervision review
```

# Scalability

No semantic limit is imposed on valid Departmental records. Page or stream at a pinned snapshot within caller policy budgets; incomplete results carry continuation or explicit coverage.

# Determinism

Pin input revisions and effective instants; order by hierarchy edition and stable relationship order. Do not use runtime wall-clock order as a business revision. Preserve historical editions after correction.

# Resource safety

Use safe Rust and checked arithmetic. Bound temporary buffers and locks; never hold a write lock through external work. Cancel at durable boundaries, and reconcile already-dispatched requests by original scoped ID.

# Errors

Distinguish InvalidInput, ScopeDenied, StaleRevision, Conflict, Unsupported and OutcomeUnknown. Surface qualified rejections separately from absent evidence or disconnected providers; report no confirmed effect until its owner receipt is known.

# Serialization

Use versioned serialization for hierarchy, edge kind, interval and authority. Carry exact quantities and explicit units, UTC instants with origin timezone where relevant, and stable IDs without lossy normalization. Preserve unknown separately from zero and absent.

# Testing

See [D134-B](../../DEPARTMENTAL-STRUCTURE-AND-AUTHORITY-ACCEPTANCE-134.md#d134-b) (NotRun). Build the acceptance fixture at this module boundary and isolate its invariant with one positive and one violating assertion. A rejected attempt must leave state and owner receipts unchanged.

## Module-specific acceptance gate

The [pinned implementation layout](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/departmental/DEPARTMENTAL-DESIGN.md#L676) declares this planned path. Nothing here asserts implemented behavior. Extend [D134-B](../../DEPARTMENTAL-STRUCTURE-AND-AUTHORITY-ACCEPTANCE-134.md#d134-b) using only scoped synthetic fixtures:

Reject operational containment cycle A to B to A. Independently valid functional oversight remains unaffected and grants no Book or organizational rights.

**NotRun.** Record frozen inputs, exact observed output and unchanged unrelated owner state.

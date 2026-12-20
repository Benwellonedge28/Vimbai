<!-- Cargo Compatibility evidence boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns cargo compatibility for Transport `load_planning`. The pinned owner design declares `src/load_planning/cargo_compatibility.rs` at line 1349.

# Does not own

This file does not own Book or tenancy membership, legal qualification, funds custody, accounting recognition, ledger posting, or the mutable records maintained by an external owner.

# Invariants

Record qualified compatible/incompatible/unknown decision from independent owner; no physical handling advice. Treat requested, planned, owner-accepted and evidenced actual outcomes as distinct. Every match and write stays within authorized tenant, Book and operator scope.

# Integration

~~~text
approved civilian resource and cargo administrative records
   ↓
Cargo Compatibility evidence boundary
   ↓
allocation review readers
~~~

# Scalability

No semantic limit is imposed on valid Transport records. Page or stream at a pinned snapshot within caller policy budgets; incomplete results carry continuation or explicit coverage.

# Determinism

Pin input revisions and effective instants; order by load proposal, line and approval edition. Do not use runtime wall-clock order as a business revision. Preserve historical editions after correction.

# Resource safety

Use safe Rust and checked arithmetic. Bound temporary buffers and locks; never hold a write lock through external work. Cancel at durable boundaries, and reconcile already-dispatched requests by original scoped ID.

# Errors

Distinguish InvalidInput, ScopeDenied, StaleRevision, Conflict, Unsupported and OutcomeUnknown. Surface qualified rejections separately from absent evidence or disconnected providers; report no confirmed effect until its owner receipt is known.

# Serialization

Use versioned serialization for load proposal revision, administrative allocation refs, qualified checks and status. Carry exact quantities and explicit units, UTC instants with origin timezone where relevant, and stable IDs without lossy normalization. Preserve unknown separately from zero and absent.

# Testing

**Proposed; NotRun.** **No implicit load clearance.** Record a civilian allocation candidate with an expired or missing qualified cargo compatibility reference. Return unresolved and no approved allocation. A current qualified acceptance may permit bookkeeping only, not physical movement or cargo handling. At the cargo compatibility boundary, make the original observation incomplete while retaining the prior qualified record. Verify the declared invariant explicitly: Record qualified compatible/incompatible/unknown decision from independent owner; no physical handling advice. Compare the independent source result, not an inferred write.

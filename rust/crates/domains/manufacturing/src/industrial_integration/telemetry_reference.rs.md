<!-- Telemetry Reference evidence boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns telemetry reference for Manufacturing `industrial_integration`. The pinned owner design declares `src/industrial_integration/telemetry_reference.rs` at line 1568.

# Does not own

This file does not own Book or tenancy membership, legal qualification, funds custody, accounting recognition, ledger posting, or the mutable records maintained by an external owner.

# Invariants

Use restricted opaque observation reference and reviewed states; do not expose operating data or parameters. Treat requested, planned, owner-accepted and evidenced actual outcomes as distinct. This contract is administrative software for ordinary civilian goods; no procedures, setpoints, process formulas, tool designs or device actuation are in scope. Every match and write stays within authorized tenant, Book and site scope.

# Integration

~~~text
approved civilian source metadata and independent issuer
   ↓
Telemetry Reference evidence boundary
   ↓
authorized read-only admin records
~~~

# Scalability

No semantic limit is imposed on valid Manufacturing records. Page or stream at a pinned snapshot within caller policy budgets; incomplete results carry continuation or explicit coverage.

# Determinism

Pin input revisions and effective instants; order by source epoch and immutable evidence revision. Do not use runtime wall-clock order as a business revision. Preserve historical editions after correction.

# Resource safety

Use safe Rust and checked arithmetic. Bound temporary buffers and locks; never hold a write lock through external work. Cancel at durable boundaries, and reconcile already-dispatched requests by original scoped ID.

# Errors

Distinguish InvalidInput, ScopeDenied, StaleRevision, Conflict, Unsupported and OutcomeUnknown. Surface qualified rejections separately from absent evidence or disconnected providers; report no confirmed effect until its owner receipt is known.

# Serialization

Use versioned serialization for opaque approved external record ID, revision, tenant/Book, review/authority state and authorized dates only; reject raw operational payloads and parameters. Carry exact quantities and explicit units, UTC instants with origin timezone where relevant, and stable IDs without lossy normalization. Preserve unknown separately from zero and absent.

# Testing

**Proposed; NotRun.** **Restricted metadata only.** Send status and opaque document-version reference through authorized administrative ingestion. Reject recipe contents, constituent/ratio fields, operating settings, test steps and actuation commands; prevent their retention, emission and use in synthetic administrative simulations. At the telemetry reference boundary, make the original observation incomplete while retaining the prior qualified record. Verify: Treat requested, planned, owner-accepted and evidenced actual outcomes as distinct. Compare source result, not an inferred write.

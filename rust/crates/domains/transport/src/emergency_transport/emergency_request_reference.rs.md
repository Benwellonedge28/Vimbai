<!-- Emergency Request Reference evidence boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns emergency request reference for Transport `emergency_transport`. The pinned owner design declares `src/emergency_transport/emergency_request_reference.rs` at line 1999.

# Does not own

This file does not own Book or tenancy membership, legal qualification, funds custody, accounting recognition, ledger posting, or the mutable records maintained by an external owner.

# Invariants

Maintain minimum necessary opaque request reference; no threat or clinical assessment. Treat requested, planned, owner-accepted and evidenced actual outcomes as distinct. Every match and write stays within authorized tenant, Book and operator scope.

# Integration

~~~text
authorized civilian service coordinator and competent reviewers
   ↓
Emergency Request Reference evidence boundary
   ↓
restricted records and administrative audit
~~~

# Scalability

No semantic limit is imposed on valid Transport records. Page or stream at a pinned snapshot within caller policy budgets; incomplete results carry continuation or explicit coverage.

# Determinism

Pin input revisions and effective instants; order by request ID and accepted revision. Do not use runtime wall-clock order as a business revision. Preserve historical editions after correction.

# Resource safety

Use safe Rust and checked arithmetic. Bound temporary buffers and locks; never hold a write lock through external work. Cancel at durable boundaries, and reconcile already-dispatched requests by original scoped ID.

# Errors

Distinguish InvalidInput, ScopeDenied, StaleRevision, Conflict, Unsupported and OutcomeUnknown. Surface qualified rejections separately from absent evidence or disconnected providers; report no confirmed effect until its owner receipt is known.

# Serialization

Use versioned serialization for opaque request ID, authorization scope, receipt kind and qualified administrative state. Carry exact quantities and explicit units, UTC instants with origin timezone where relevant, and stable IDs without lossy normalization. Preserve unknown separately from zero and absent.

# Testing

**Proposed; NotRun.** **Confidential administrative context.** Track an authorized civilian priority request and accepted administrative assignment. No public disclosure, medical determination or movement command follows; absent matching handoff record leaves completion unknown. Revoked reader cannot replay protected data. At the emergency request reference boundary, make the original observation incomplete while retaining the prior qualified record. Verify the declared invariant explicitly: Treat requested, planned, owner-accepted and evidenced actual outcomes as distinct. Compare the independent source result, not an inferred write.

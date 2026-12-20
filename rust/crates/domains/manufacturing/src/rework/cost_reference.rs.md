<!-- Cost Reference evidence boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns cost reference for Manufacturing `rework`. The pinned owner design declares `src/rework/cost_reference.rs` at line 1438.

# Does not own

This file does not own Book or tenancy membership, legal qualification, funds custody, accounting recognition, ledger posting, or the mutable records maintained by an external owner.

# Invariants

Bind qualified Costing estimate or actual separately from work approval and posting. Treat requested, planned, owner-accepted and evidenced actual outcomes as distinct. This contract is administrative software for ordinary civilian goods; no procedures, setpoints, process formulas, tool designs or device actuation are in scope. Every match and write stays within authorized tenant, Book and site scope.

# Integration

~~~text
competent civilian supervisors and qualified relevant receipts
   ↓
Cost Reference evidence boundary
   ↓
work records and review
~~~

# Scalability

No semantic limit is imposed on valid Manufacturing records. Page or stream at a pinned snapshot within caller policy budgets; incomplete results carry continuation or explicit coverage.

# Determinism

Pin input revisions and effective instants; order by lot and qualified decision revision. Do not use runtime wall-clock order as a business revision. Preserve historical editions after correction.

# Resource safety

Use safe Rust and checked arithmetic. Bound temporary buffers and locks; never hold a write lock through external work. Cancel at durable boundaries, and reconcile already-dispatched requests by original scoped ID.

# Errors

Distinguish InvalidInput, ScopeDenied, StaleRevision, Conflict, Unsupported and OutcomeUnknown. Surface qualified rejections separately from absent evidence or disconnected providers; report no confirmed effect until its owner receipt is known.

# Serialization

Use versioned serialization for lot, accepted administrative rework scope and evidence status. Carry exact quantities and explicit units, UTC instants with origin timezone where relevant, and stable IDs without lossy normalization. Preserve unknown separately from zero and absent.

# Testing

**Proposed; NotRun.** **Administrative rework does not release.** Two held ordinary units have accepted administrative rework evidence. Without separately qualified quality disposition and competent release they stay held, and no physical procedure or automatic stock status is generated. At the cost reference boundary, make the original observation incomplete while retaining the prior qualified record. Verify: Bind qualified Costing estimate or actual separately from work approval and posting. Compare source result, not an inferred write.

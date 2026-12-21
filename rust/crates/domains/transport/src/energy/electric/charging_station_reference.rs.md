<!-- Charging Station Reference evidence boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns charging station reference for Transport `energy/electric`. The pinned owner design declares `src/energy/electric/charging_station_reference.rs` at line 1596.

# Does not own

This file does not own Book or tenancy membership, legal qualification, funds custody, accounting recognition, ledger posting, or the mutable records maintained by an external owner.

# Invariants

Link competent location/compatibility declaration; no physical connection or handling guidance. Treat requested, planned, owner-accepted and evidenced actual outcomes as distinct. Every match and write stays within authorized tenant, Book and operator scope.

# Integration

~~~text
qualified meter, purchase and stock issue evidence
   ↓
Charging Station Reference evidence boundary
   ↓
fleet cost/resource readers
~~~

# Scalability

No semantic limit is imposed on valid Transport records. Page or stream at a pinned snapshot within caller policy budgets; incomplete results carry continuation or explicit coverage.

# Determinism

Pin input revisions and effective instants; order by session, observed sequence and evidence revision. Do not use runtime wall-clock order as a business revision. Preserve historical editions after correction.

# Resource safety

Use safe Rust and checked arithmetic. Bound temporary buffers and locks; never hold a write lock through external work. Cancel at durable boundaries, and reconcile already-dispatched requests by original scoped ID.

# Errors

Distinguish InvalidInput, ScopeDenied, StaleRevision, Conflict, Unsupported and OutcomeUnknown. Surface qualified rejections separately from absent evidence or disconnected providers; report no confirmed effect until its owner receipt is known.

# Serialization

Use versioned serialization for vehicle/session, measurement basis, unit, source revision and receipt kind. Carry exact quantities and explicit units, UTC instants with origin timezone where relevant, and stable IDs without lossy normalization. Preserve unknown separately from zero and absent.

# Testing

**Proposed; NotRun.** **Consumption versus purchase.** For 100 km accepted distance and 8 L metered consumption, with 10 L purchased, the qualified consumption metric is 8 L/100 km, not 10. Unknown distance gives unknown metric; known zero denominator is NotApplicable. Financial/payment outcome remains independent. At the charging station reference boundary, make the original observation incomplete while retaining the prior qualified record. Verify the declared invariant explicitly: Treat requested, planned, owner-accepted and evidenced actual outcomes as distinct. Compare the independent source result, not an inferred write.

<!-- Energy delivered; planned design only, no implementation claimed. -->

# Ownership

This file owns energy delivered for Transport `energy/electric`. The pinned owner design declares `src/energy/electric/energy_delivered.rs` at line 1598.

# Does not own

This file does not own Book or tenancy membership, legal qualification, funds custody, accounting recognition, ledger posting, or the mutable records maintained by an external owner.

# Invariants

Bind metered energy to one qualified session and supplier receipt; purchased and measured quantities can differ. Treat requested, planned, owner-accepted and evidenced actual outcomes as distinct. Every match and write stays within authorized tenant, Book and operator scope.

# Integration

~~~text
qualified meter, purchase and stock issue evidence
   ↓
Energy delivered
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

**Proposed; NotRun.** Original named scenario: For 100 km accepted distance and 8 L metered consumption, with 10 L purchased, the qualified consumption metric is 8 L/100 km, not 10. Unknown distance gives unknown metric; known zero denominator is NotApplicable. Financial/payment outcome remains independent. Module-only assertion: A charging session reports ten delivered units and twelve billed units; retain ten as measured delivery and preserve twelve only as separately sourced billing.

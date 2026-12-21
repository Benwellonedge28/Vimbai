<!-- Availability Evidence evidence boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns availability evidence for Manufacturing `maintenance_coordination`. The pinned owner design declares `src/maintenance_coordination/availability_evidence.rs` at line 1498.

# Does not own

This file does not own Book or tenancy membership, legal qualification, funds custody, accounting recognition, ledger posting, or the mutable records maintained by an external owner.

# Invariants

Consume qualified maintenance owner release/hold and scope, not implied readiness. Treat requested, planned, owner-accepted and evidenced actual outcomes as distinct. This contract is administrative software for ordinary civilian goods; no procedures, setpoints, process formulas, tool designs or device actuation are in scope. Every match and write stays within authorized tenant, Book and site scope.

# Integration

~~~text
competent civilian maintenance evidence
   ↓
Availability Evidence evidence boundary
   ↓
administrative scheduling records
~~~

# Scalability

No semantic limit is imposed on valid Manufacturing records. Page or stream at a pinned snapshot within caller policy budgets; incomplete results carry continuation or explicit coverage.

# Determinism

Pin input revisions and effective instants; order by resource and approved effective review edition. Do not use runtime wall-clock order as a business revision. Preserve historical editions after correction.

# Resource safety

Use safe Rust and checked arithmetic. Bound temporary buffers and locks; never hold a write lock through external work. Cancel at durable boundaries, and reconcile already-dispatched requests by original scoped ID.

# Errors

Distinguish InvalidInput, ScopeDenied, StaleRevision, Conflict, Unsupported and OutcomeUnknown. Surface qualified rejections separately from absent evidence or disconnected providers; report no confirmed effect until its owner receipt is known.

# Serialization

Use versioned serialization for equipment, window and qualified independent restriction/release refs. Carry exact quantities and explicit units, UTC instants with origin timezone where relevant, and stable IDs without lossy normalization. Preserve unknown separately from zero and absent.

# Testing

**Proposed; NotRun.** **Current independent qualification.** Given expired qualification, valid prior revision and a separate current incompatible scope, reject qualified scheduling/release. After a matching current disposition only its approved administrative scope advances. No physical action or settings follow. At the availability evidence boundary, make the original observation incomplete while retaining the prior qualified record. Verify: Consume qualified maintenance owner release/hold and scope, not implied readiness. Compare source result, not an inferred write.

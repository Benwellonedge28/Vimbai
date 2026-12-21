<!-- Availability; planned design only, no implementation claimed. -->

# Ownership

This file owns availability for Manufacturing `tooling`. The pinned owner design declares `src/tooling/availability.rs` at line 1480.

# Does not own

This file does not own Book or tenancy membership, legal qualification, funds custody, accounting recognition, ledger posting, or the mutable records maintained by an external owner.

# Invariants

Check approved availability provenance and hold scope, not tool fitness certification. Treat requested, planned, owner-accepted and evidenced actual outcomes as distinct. This contract is administrative software for ordinary civilian goods; no procedures, setpoints, process formulas, tool designs or device actuation are in scope. Every match and write stays within authorized tenant, Book and site scope.

# Integration

~~~text
qualified ordinary equipment/tool administrative evidence
   ↓
Availability
   ↓
civilian capacity and review records
~~~

# Scalability

No semantic limit is imposed on valid Manufacturing records. Page or stream at a pinned snapshot within caller policy budgets; incomplete results carry continuation or explicit coverage.

# Determinism

Pin input revisions and effective instants; order by qualified tool/reference and scope revision. Do not use runtime wall-clock order as a business revision. Preserve historical editions after correction.

# Resource safety

Use safe Rust and checked arithmetic. Bound temporary buffers and locks; never hold a write lock through external work. Cancel at durable boundaries, and reconcile already-dispatched requests by original scoped ID.

# Errors

Distinguish InvalidInput, ScopeDenied, StaleRevision, Conflict, Unsupported and OutcomeUnknown. Surface qualified rejections separately from absent evidence or disconnected providers; report no confirmed effect until its owner receipt is known.

# Serialization

Use versioned serialization for tool ID, availability and opaque independent qualification. Carry exact quantities and explicit units, UTC instants with origin timezone where relevant, and stable IDs without lossy normalization. Preserve unknown separately from zero and absent.

# Testing

**Proposed; NotRun.** Current independent qualification. Given expired qualification, valid prior revision and a separate current incompatible scope, reject qualified scheduling/release. After a matching current disposition only its approved administrative scope advances. No physical action or settings follow. At the availability boundary, verify that check approved availability provenance and hold scope, not tool fitness certification. Record unfinished coverage separately.

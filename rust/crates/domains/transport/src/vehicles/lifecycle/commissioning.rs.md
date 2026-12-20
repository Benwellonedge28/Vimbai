<!-- Commissioning; planned design only, no implementation claimed. -->

# Ownership

This file owns commissioning for Transport `vehicles/lifecycle`. The pinned owner design declares `src/vehicles/lifecycle/commissioning.rs` at line 713.

# Does not own

This file does not own Book or tenancy membership, legal qualification, funds custody, accounting recognition, ledger posting, or the mutable records maintained by an external owner.

# Invariants

Require independently qualified acceptance, not work completion, before operational eligibility. Treat requested, planned, owner-accepted and evidenced actual outcomes as distinct. Every match and write stays within authorized tenant, Book and operator scope.

# Integration

~~~text
qualified registrars, equipment and Assets owners
   ↓
Commissioning
   ↓
fleet and dispatch readers
~~~

# Scalability

No semantic limit is imposed on valid Transport records. Page or stream at a pinned snapshot within caller policy budgets; incomplete results carry continuation or explicit coverage.

# Determinism

Pin input revisions and effective instants; order by vehicle ID and governing revision. Do not use runtime wall-clock order as a business revision. Preserve historical editions after correction.

# Resource safety

Use safe Rust and checked arithmetic. Bound temporary buffers and locks; never hold a write lock through external work. Cancel at durable boundaries, and reconcile already-dispatched requests by original scoped ID.

# Errors

Distinguish InvalidInput, ScopeDenied, StaleRevision, Conflict, Unsupported and OutcomeUnknown. Surface qualified rejections separately from absent evidence or disconnected providers; report no confirmed effect until its owner receipt is known.

# Serialization

Use versioned serialization for vehicle ID, configuration edition, authority validity and allocation state. Carry exact quantities and explicit units, UTC instants with origin timezone where relevant, and stable IDs without lossy normalization. Preserve unknown separately from zero and absent.

# Testing

**Proposed; NotRun.** Fleet allocation and asset identity. Two tenant-scoped vehicles have the same display identifier but distinct verified IDs. Reassign one under current expected revision and leave prior membership intact; second concurrent reassignment cannot overwrite the winner. A registration, asset link or accounting disposal cannot grant readiness. For commissioning, use the following isolated fixture assertion: Record an estimate and independently evidenced actual for the same scoped object. Equal numeric values must not elevate the estimate or double-count the qualified result.

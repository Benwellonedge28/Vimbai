<!-- Vehicles characteristics interface boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns the scoped vehicles characteristics public surface, including accessibility.rs, capacity_reference.rs, dimensions.rs, energy_type.rs, equipment_reference.rs, operating_capabilities.rs, weight_constraints.rs. The pinned owner design declares `src/vehicles/characteristics/mod.rs` at line 686.

# Does not own

This file does not own Book or tenancy membership, legal qualification, funds custody, accounting recognition, ledger posting, or the mutable records maintained by an external owner.

# Invariants

Export stable approved interfaces for `accessibility.rs`, `capacity_reference.rs`, `dimensions.rs`, `energy_type.rs`, `equipment_reference.rs`, `operating_capabilities.rs`, `weight_constraints.rs`. Module registration must neither create records nor choose defaults for missing authorities. Treat requested, planned, owner-accepted and evidenced actual outcomes as distinct. Every match and write stays within authorized tenant, Book and operator scope.

# Integration

~~~text
qualified registrars, equipment and Assets owners
   ↓
Vehicles characteristics interface boundary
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

**Proposed; NotRun.** Fleet allocation and asset identity. Two tenant-scoped vehicles have the same display identifier but distinct verified IDs. Reassign one under current expected revision and leave prior membership intact; second concurrent reassignment cannot overwrite the winner. A registration, asset link or accounting disposal cannot grant readiness. For vehicles characteristics, use the following isolated fixture assertion: Import the named documented public surface for accessibility.rs, capacity_reference.rs, dimensions.rs, energy_type.rs, equipment_reference.rs, operating_capabilities.rs, weight_constraints.rs in a synthetic fixture. Observe no owner effects from import. The actual case call returns a typed result under its original scope without substituting missing owner evidence.

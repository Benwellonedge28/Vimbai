<!-- Src Capacity composition contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the declared module boundary and its named canonical children: `allocation/mod.rs`, `capacity_availability.rs`, `capacity_constraint.rs`, `capacity_definition.rs`, `capacity_dimension.rs`, `capacity_snapshot.rs`. The pinned owner design declares `src/capacity/mod.rs` at line 1066.

# Does not own

This file does not own Book or tenancy membership, legal qualification, funds custody, accounting recognition, ledger posting, or the mutable records maintained by an external owner.

# Invariants

Export stable approved interfaces for `allocation`, `capacity_availability.rs`, `capacity_constraint.rs`, `capacity_definition.rs`, `capacity_dimension.rs`, `capacity_snapshot.rs`, `controls`, `freight`, `passenger`. Module registration must neither create records nor choose defaults for missing authorities. Treat requested, planned, owner-accepted and evidenced actual outcomes as distinct. Every match and write stays within authorized tenant, Book and operator scope. Preserve child authority for `allocation/mod.rs`, `capacity_availability.rs`, `capacity_constraint.rs`, `capacity_definition.rs`, `capacity_dimension.rs`, `capacity_snapshot.rs`; declaring these interfaces does not accept a record or create an owner effect.

# Integration

~~~text
owner-supplied capacity and accepted claims
   ↓
Src Capacity composition contract
   ↓
dispatch and reservation ports
~~~

# Scalability

No semantic limit is imposed on valid Transport records. Page or stream at a pinned snapshot within caller policy budgets; incomplete results carry continuation or explicit coverage.

# Determinism

Pin input revisions and effective instants; order by scope, resource ID and allocation revision. Do not use runtime wall-clock order as a business revision. Preserve historical editions after correction.

# Resource safety

Use safe Rust and checked arithmetic. Bound temporary buffers and locks; never hold a write lock through external work. Cancel at durable boundaries, and reconcile already-dispatched requests by original scoped ID.

# Errors

Distinguish InvalidInput, ScopeDenied, StaleRevision, Conflict, Unsupported and OutcomeUnknown. Surface qualified rejections separately from absent evidence or disconnected providers; report no confirmed effect until its owner receipt is known.

# Serialization

Use versioned serialization for resource ID, exact unit, availability revision, interval and receipt kind. Carry exact quantities and explicit units, UTC instants with origin timezone where relevant, and stable IDs without lossy normalization. Preserve unknown separately from zero and absent.

# Testing

**Proposed; NotRun.** **Capacity and facility allocation.** Start with 3 qualified slots in [08:00,09:00), including one accessible slot. Race two claims for that last accessible slot; exactly one wins, with no duplicate decrement. Adjacent [09:00,10:00) does not overlap, and a still-unknown owner outcome cannot free a committed slot. Independently exercise the boundary with `allocation/mod.rs`, `capacity_availability.rs`, `capacity_constraint.rs`, `capacity_definition.rs`, `capacity_dimension.rs`, `capacity_snapshot.rs`. Remove a prerequisite from the synthetic manifest: report incomplete data without substituting a different child result or creating a source effect.

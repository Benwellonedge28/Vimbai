<!-- Movement instruction; planned design only, no implementation claimed. -->

# Ownership

This file owns movement instruction for Transport `facilities/yards`. The pinned owner design declares `src/facilities/yards/movement_instruction.rs` at line 844.

# Does not own

This file does not own Book or tenancy membership, legal qualification, funds custody, accounting recognition, ledger posting, or the mutable records maintained by an external owner.

# Invariants

Carry a dispatcher-supplied yard planning record identifier and revision only; no routing commands or equipment control. Treat requested, planned, owner-accepted and evidenced actual outcomes as distinct. Every match and write stays within authorized tenant, Book and operator scope.

# Integration

~~~text
facility owner and accepted civil service operations
   ↓
Movement instruction
   ↓
slot and service planner
~~~

# Scalability

No semantic limit is imposed on valid Transport records. Page or stream at a pinned snapshot within caller policy budgets; incomplete results carry continuation or explicit coverage.

# Determinism

Pin input revisions and effective instants; order by resource ID, normalized bounds and owner revision. Do not use runtime wall-clock order as a business revision. Preserve historical editions after correction.

# Resource safety

Use safe Rust and checked arithmetic. Bound temporary buffers and locks; never hold a write lock through external work. Cancel at durable boundaries, and reconcile already-dispatched requests by original scoped ID.

# Errors

Distinguish InvalidInput, ScopeDenied, StaleRevision, Conflict, Unsupported and OutcomeUnknown. Surface qualified rejections separately from absent evidence or disconnected providers; report no confirmed effect until its owner receipt is known.

# Serialization

Use versioned serialization for facility resource ID, time window, capacity dimensions, evidence status. Carry exact quantities and explicit units, UTC instants with origin timezone where relevant, and stable IDs without lossy normalization. Preserve unknown separately from zero and absent.

# Testing

**Proposed; NotRun.** Capacity and facility allocation. Start with 3 qualified slots in [08:00,09:00), including one accessible slot. Race two claims for that last accessible slot; exactly one wins, with no duplicate decrement. Adjacent [09:00,10:00) does not overlap, and a still-unknown owner outcome cannot free a committed slot. For movement instruction, use the following isolated fixture assertion: Record an estimate and independently evidenced actual for the same scoped object. Equal numeric values must not elevate the estimate or double-count the qualified result.

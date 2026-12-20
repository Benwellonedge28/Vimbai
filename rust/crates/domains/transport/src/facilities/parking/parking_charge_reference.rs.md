<!-- Transport parking charge reference contract; planned design only, no implementation claimed. -->

# Ownership

This file owns parking charge reference for Transport `facilities/parking`. Planned Rust target: `src/facilities/parking/parking_charge_reference.rs`. This is a design contract, not an existing callable interface.

# Does not own

This file does not own Book or tenancy membership, legal qualification, funds custody, accounting recognition, ledger posting, or the mutable records maintained by an external owner; no live dispatch, equipment or vehicle control, hazardous procedures or financial effect.

# Invariants

Link exact currency fee estimate, charge or receipt by kind; usage does not independently settle charge.

# Integration

~~~text
facility owner and accepted civil service operations
   ↓
Transport parking charge reference contract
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

**Proposed; NotRun.** **Capacity and facility allocation.** Start with 3 qualified slots in [08:00,09:00), including one accessible slot. Race two claims for that last accessible slot; exactly one wins, with no duplicate decrement. Adjacent [09:00,10:00) does not overlap, and a still-unknown owner outcome cannot free a committed slot. Verify the parking charge reference result tracks its own scoped evidence; an unavailable owner result stays unresolved.

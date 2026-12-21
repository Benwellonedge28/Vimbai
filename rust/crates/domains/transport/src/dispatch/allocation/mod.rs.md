# Ownership

This file owns dispatch / allocation module boundary for Transport `dispatch/allocation`. Planned Rust target: `src/dispatch/allocation/mod.rs`. This is a design contract, not an existing callable interface.

Exact owning design pin: [rust/crates/domains/transport/TRANSPORT-DESIGN.md:993](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/transport/TRANSPORT-DESIGN.md#L993).

# Does not own

This file does not own Book or tenancy membership, legal qualification, funds custody, accounting recognition, ledger posting, or the mutable records maintained by an external owner.

# Invariants

Export stable approved interfaces for `capacity_allocation.rs`, `crew_allocation.rs`, `driver_allocation.rs`, `facility_allocation.rs`, `vehicle_allocation.rs`. Module registration must neither create records nor choose defaults for missing authorities. Treat requested, planned, owner-accepted and evidenced actual outcomes as distinct. Every match and write stays within authorized tenant, Book and operator scope.

**File-specific invariant:** Compose ordinary parcel-service administrative capacity, staffing, room booking and assignment report metadata independently of actual reservations, dispatch or routing. Direct owner-local child contracts: `capacity_allocation.rs.md`, `crew_allocation.rs.md`, `driver_allocation.rs.md`, `facility_allocation.rs.md`, `vehicle_allocation.rs.md`.

# Integration

```text
approved demand and qualified resource availability
   ↓
dispatch / allocation module boundary
   ↓
trip assignment reader and operations staff
```

# Scalability

No semantic limit is imposed on valid Transport records. Page or stream at a pinned snapshot within caller policy budgets; incomplete results carry continuation or explicit coverage.

# Determinism

Pin input revisions and effective instants; order by dated service occurrence, operation and result revision. Do not use runtime wall-clock order as a business revision. Preserve historical editions after correction.

# Resource safety

Use safe Rust and checked arithmetic. Bound temporary buffers and locks; never hold a write lock through external work. Cancel at durable boundaries, and reconcile already-dispatched requests by original scoped ID.

# Errors

Distinguish InvalidInput, ScopeDenied, StaleRevision, Conflict, Unsupported and OutcomeUnknown. Surface qualified rejections separately from absent evidence or disconnected providers; report no confirmed effect until its owner receipt is known.

# Serialization

Use versioned serialization for dispatch action, expected revision, resource ID, owner and result status. Carry exact quantities and explicit units, UTC instants with origin timezone where relevant, and stable IDs without lossy normalization. Preserve unknown separately from zero and absent.

# Testing

See [T123-G](../../../TRANSPORT-PLANNING-AND-DISPATCH-ACCEPTANCE-123.md#t123-g) (NotRun). In isolation, instantiate the boundary against a capability-limited in-memory port and prove importing or registering it performs no domain write.

**File-specific proposed acceptance (NotRun):** Facade sees a reported administrative facility reservation request and reviewed staffing note, but no reservation receipt. Return notes independently, no facility or vehicle action.

Original acceptance trace: `rust/crates/domains/transport/TRANSPORT-PLANNING-AND-DISPATCH-ACCEPTANCE-123.md#t123-g`. This is design qualification only; execution and owner acceptance remain NotRun.

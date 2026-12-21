<!-- Src Capacity Allocation module boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns composition of the named allocation module interfaces, including `capacity_commitment.rs`, `capacity_expiration.rs`, `capacity_hold.rs`, `capacity_release.rs`, `delegated_capacity.rs`. The pinned owner design declares `src/capacity/allocation/mod.rs` at line 1074.

# Does not own

This file does not own another crate’s authority, runtime effects from module import, or implementation of its child modules.

# Invariants

Export stable approved interfaces for `capacity_commitment.rs`, `capacity_expiration.rs`, `capacity_hold.rs`, `capacity_release.rs`, `delegated_capacity.rs`. Module registration must neither create records nor choose defaults for missing authorities. Treat requested, planned, owner-accepted and evidenced actual outcomes as distinct. Every match and write stays within authorized tenant, Book and operator scope. Expose each previously verified child interface only in its declared role: `capacity_commitment.rs`, `capacity_expiration.rs`, `capacity_hold.rs`, `capacity_release.rs`, `delegated_capacity.rs`. Importing the group dispatches no work.

# Integration

~~~text
owner-supplied capacity and accepted claims
   ↓
Src Capacity Allocation module boundary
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

**Proposed; NotRun.** Capacity and facility allocation. Start with 3 qualified slots in [08:00,09:00), including one accessible slot. Race two claims for that last accessible slot; exactly one wins, with no duplicate decrement. Adjacent [09:00,10:00) does not overlap, and a still-unknown owner outcome cannot free a committed slot. In a synthetic composition fixture, import each previously qualified child (`capacity_commitment.rs`, `capacity_expiration.rs`, `capacity_hold.rs`, `capacity_release.rs`, `delegated_capacity.rs`) from the owner module and compare its typed scope with the declared evidence. A child missing or from an incompatible scope must not silently reappear via a sibling export. Observe no service calls or owner writes when importing this module.

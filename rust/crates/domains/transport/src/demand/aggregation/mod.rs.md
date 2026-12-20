<!-- Src Demand Aggregation composition boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns the src demand aggregation module surface and declared child composition, including `location_demand.rs`, `route_demand.rs`, `temporal_demand.rs`, `unmet_demand.rs`. The pinned owner design declares `src/demand/aggregation/mod.rs` at line 573.

# Does not own

This file does not own reinterpreting child records, system-wide authority, or external effects on import.

# Invariants

Export stable approved interfaces for `location_demand.rs`, `route_demand.rs`, `temporal_demand.rs`, `unmet_demand.rs`. Module registration must neither create records nor choose defaults for missing authorities. Treat requested, planned, owner-accepted and evidenced actual outcomes as distinct. Every match and write stays within authorized tenant, Book and operator scope. Keep the previously verified interfaces `location_demand.rs`, `route_demand.rs`, `temporal_demand.rs`, `unmet_demand.rs` in their declared ownership scopes. Composition does not itself apply a business effect.

# Integration

~~~text
scoped requestors and qualified observers
   ↓
Src Demand Aggregation composition boundary
   ↓
service planner and forecasts
~~~

# Scalability

No semantic limit is imposed on valid Transport records. Page or stream at a pinned snapshot within caller policy budgets; incomplete results carry continuation or explicit coverage.

# Determinism

Pin input revisions and effective instants; order by scope, request ID and source revision. Do not use runtime wall-clock order as a business revision. Preserve historical editions after correction.

# Resource safety

Use safe Rust and checked arithmetic. Bound temporary buffers and locks; never hold a write lock through external work. Cancel at durable boundaries, and reconcile already-dispatched requests by original scoped ID.

# Errors

Distinguish InvalidInput, ScopeDenied, StaleRevision, Conflict, Unsupported and OutcomeUnknown. Surface qualified rejections separately from absent evidence or disconnected providers; report no confirmed effect until its owner receipt is known.

# Serialization

Use versioned serialization for request ID, exact units, observation provenance, accepted counts and period. Carry exact quantities and explicit units, UTC instants with origin timezone where relevant, and stable IDs without lossy normalization. Preserve unknown separately from zero and absent.

# Testing

**Proposed; NotRun.** Demand versus journey evidence. Record a request for 4 and an authorized split; confirm 3 seats and keep 1 outstanding. A missing transfer scan does not establish successful or missed connection, and a neighbor-book request cannot retrieve travel details. Forecast output cannot repair the unconfirmed allocation. Exercise the composition with the verified neighboring interfaces `location_demand.rs`, `route_demand.rs`, `temporal_demand.rs`, `unmet_demand.rs`. Omit one required child from the synthetic manifest to verify explicit incomplete composition; the remaining children must preserve their own contracts and no external effect occurs.

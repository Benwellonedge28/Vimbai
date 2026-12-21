<!-- Src Demand interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `aggregation/mod.rs`, `demand_context.rs`, `demand_observation.rs`, `demand_priority.rs`, `demand_registry.rs`, `demand_request.rs`, `forecasting/mod.rs`. The pinned owner design declares `src/demand/mod.rs` at line 557.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Export stable approved interfaces for `aggregation`, `demand_context.rs`, `demand_observation.rs`, `demand_priority.rs`, `demand_registry.rs`, `demand_request.rs`, `forecasting`, `requests`. Module registration must neither create records nor choose defaults for missing authorities. Treat requested, planned, owner-accepted and evidenced actual outcomes as distinct. Every match and write stays within authorized tenant, Book and operator scope. Verify the declared composition of these previously qualified child contracts: `aggregation/mod.rs`, `demand_context.rs`, `demand_observation.rs`, `demand_priority.rs`, `demand_registry.rs`, `demand_request.rs`, `forecasting/mod.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
scoped requestors and qualified observers
   ↓
Src Demand interface composition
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

**Proposed; NotRun.** Demand versus journey evidence. Record a request for 4 and an authorized split; confirm 3 seats and keep 1 outstanding. A missing transfer scan does not establish successful or missed connection, and a neighbor-book request cannot retrieve travel details. Forecast output cannot repair the unconfirmed allocation. For this module, compare closure over `aggregation/mod.rs`, `demand_context.rs`, `demand_observation.rs`, `demand_priority.rs`, `demand_registry.rs`, `demand_request.rs`, `forecasting/mod.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.

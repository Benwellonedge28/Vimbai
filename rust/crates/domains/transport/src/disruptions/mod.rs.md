<!-- Src Disruptions interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `disruption_context.rs`, `disruption_impact.rs`, `disruption_record.rs`, `missed_connection.rs`, `resource_failure.rs`, `route_closure.rs`, `service_delay.rs`. The pinned owner design declares `src/disruptions/mod.rs` at line 1970.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Export stable approved interfaces for `disruption_context.rs`, `disruption_impact.rs`, `disruption_record.rs`, `missed_connection.rs`, `resolution`, `resource_failure.rs`, `response`, `route_closure.rs`, `service_delay.rs`. Module registration must neither create records nor choose defaults for missing authorities. Treat requested, planned, owner-accepted and evidenced actual outcomes as distinct. Every match and write stays within authorized tenant, Book and operator scope. Verify the declared composition of these previously qualified child contracts: `disruption_context.rs`, `disruption_impact.rs`, `disruption_record.rs`, `missed_connection.rs`, `resource_failure.rs`, `route_closure.rs`, `service_delay.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
authorized civilian service owner and observed trip facts
   ↓
Src Disruptions interface composition
   ↓
recovery planners and scoped notifications
~~~

# Scalability

No semantic limit is imposed on valid Transport records. Page or stream at a pinned snapshot within caller policy budgets; incomplete results carry continuation or explicit coverage.

# Determinism

Pin input revisions and effective instants; order by occurrence, accepted event sequence and revision. Do not use runtime wall-clock order as a business revision. Preserve historical editions after correction.

# Resource safety

Use safe Rust and checked arithmetic. Bound temporary buffers and locks; never hold a write lock through external work. Cancel at durable boundaries, and reconcile already-dispatched requests by original scoped ID.

# Errors

Distinguish InvalidInput, ScopeDenied, StaleRevision, Conflict, Unsupported and OutcomeUnknown. Surface qualified rejections separately from absent evidence or disconnected providers; report no confirmed effect until its owner receipt is known.

# Serialization

Use versioned serialization for disruption ID, affected service revision, resolution and evidence kind. Carry exact quantities and explicit units, UTC instants with origin timezone where relevant, and stable IDs without lossy normalization. Preserve unknown separately from zero and absent.

# Testing

**Proposed; NotRun.** Closure and qualified replacement. Cancel a future leg under authority and record proposed replacement. Keep passenger rebook and shipment reassign pending until separate accepted allocations. Prior carried/delivered facts stay intact; a queued alert does not prove it reached a recipient. For this module, compare closure over `disruption_context.rs`, `disruption_impact.rs`, `disruption_record.rs`, `missed_connection.rs`, `resource_failure.rs`, `route_closure.rs`, `service_delay.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.

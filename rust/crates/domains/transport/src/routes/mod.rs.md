<!-- Routes interface boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns the scoped routes public surface, including route.rs, route_constraints.rs, route_direction.rs, route_distance.rs, route_duration.rs, route_geometry_reference.rs, route_registry.rs, route_revision.rs. The pinned owner design declares `src/routes/mod.rs` at line 768.

# Does not own

This file does not own Book or tenancy membership, legal qualification, funds custody, accounting recognition, ledger posting, or the mutable records maintained by an external owner.

# Invariants

Export stable approved interfaces for `patterns`, `planning`, `route.rs`, `route_constraints.rs`, `route_direction.rs`, `route_distance.rs`, `route_duration.rs`, `route_geometry_reference.rs`, `route_registry.rs`, `route_revision.rs`, `segments`. Module registration must neither create records nor choose defaults for missing authorities. Treat requested, planned, owner-accepted and evidenced actual outcomes as distinct. Every match and write stays within authorized tenant, Book and operator scope.

# Integration

~~~text
approved civilian routing planner
   ↓
Routes interface boundary
   ↓
timetable and historical trip reader
~~~

# Scalability

No semantic limit is imposed on valid Transport records. Page or stream at a pinned snapshot within caller policy budgets; incomplete results carry continuation or explicit coverage.

# Determinism

Pin input revisions and effective instants; order by route edition and segment occurrence sequence. Do not use runtime wall-clock order as a business revision. Preserve historical editions after correction.

# Resource safety

Use safe Rust and checked arithmetic. Bound temporary buffers and locks; never hold a write lock through external work. Cancel at durable boundaries, and reconcile already-dispatched requests by original scoped ID.

# Errors

Distinguish InvalidInput, ScopeDenied, StaleRevision, Conflict, Unsupported and OutcomeUnknown. Surface qualified rejections separately from absent evidence or disconnected providers; report no confirmed effect until its owner receipt is known.

# Serialization

Use versioned serialization for route revision, occurrence ID/order, validity and direction. Carry exact quantities and explicit units, UTC instants with origin timezone where relevant, and stable IDs without lossy normalization. Preserve unknown separately from zero and absent.

# Testing

**Proposed; NotRun.** Route and topology revisions. Use circular A→B→A with distinct A occurrence IDs, only directed edges and an approved initial route. Publish a new revision without B. An existing trip still refers to its original ordered stops; a planning query cannot manufacture reverse links or treat missing distance as zero. For routes, use the following isolated fixture assertion: Import the named documented public surface for route.rs, route_constraints.rs, route_direction.rs, route_distance.rs, route_duration.rs, route_geometry_reference.rs, route_registry.rs, route_revision.rs in a synthetic fixture. Observe no owner effects from import. The actual case call returns a typed result under its original scope without substituting missing owner evidence.

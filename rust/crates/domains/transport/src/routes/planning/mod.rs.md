<!-- Src Routes Planning module boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns composition of the named planning module interfaces, including `alternative_route.rs`, `route_plan.rs`, `route_publication.rs`, `route_validation.rs`. The pinned owner design declares `src/routes/planning/mod.rs` at line 793.

# Does not own

This file does not own another crate’s authority, runtime effects from module import, or implementation of its child modules.

# Invariants

Export stable approved interfaces for `alternative_route.rs`, `route_plan.rs`, `route_publication.rs`, `route_validation.rs`, `routing_provider_binding.rs`. Module registration must neither create records nor choose defaults for missing authorities. Treat requested, planned, owner-accepted and evidenced actual outcomes as distinct. Every match and write stays within authorized tenant, Book and operator scope. Expose each previously verified child interface only in its declared role: `alternative_route.rs`, `route_plan.rs`, `route_publication.rs`, `route_validation.rs`. Importing the group dispatches no work.

# Integration

~~~text
approved civilian routing planner
   ↓
Src Routes Planning module boundary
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

**Proposed; NotRun.** Route and topology revisions. Use circular A→B→A with distinct A occurrence IDs, only directed edges and an approved initial route. Publish a new revision without B. An existing trip still refers to its original ordered stops; a planning query cannot manufacture reverse links or treat missing distance as zero. In a synthetic composition fixture, import each previously qualified child (`alternative_route.rs`, `route_plan.rs`, `route_publication.rs`, `route_validation.rs`) from the owner module and compare its typed scope with the declared evidence. A child missing or from an incompatible scope must not silently reappear via a sibling export. Observe no service calls or owner writes when importing this module.

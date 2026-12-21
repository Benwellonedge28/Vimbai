<!-- Src Integration Catalogue module boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns composition of the named catalogue module interfaces, including `availability_fact.rs`, `commercial_snapshot.rs`, `offering_reference.rs`, `price_reference.rs`. The pinned owner design declares `src/integration/catalogue/mod.rs` at line 2052.

# Does not own

This file does not own another crate’s authority, runtime effects from module import, or implementation of its child modules.

# Invariants

Export stable approved interfaces for `availability_fact.rs`, `commercial_snapshot.rs`, `offering_reference.rs`, `price_reference.rs`. Module registration must neither create records nor choose defaults for missing authorities. Treat requested, planned, owner-accepted and evidenced actual outcomes as distinct. Every match and write stays within authorized tenant, Book and operator scope. Expose each previously verified child interface only in its declared role: `availability_fact.rs`, `commercial_snapshot.rs`, `offering_reference.rs`, `price_reference.rs`. Importing the group dispatches no work.

# Integration

~~~text
approved domain sources and Transport events
   ↓
Src Integration Catalogue module boundary
   ↓
qualified domain ports
~~~

# Scalability

No semantic limit is imposed on valid Transport records. Page or stream at a pinned snapshot within caller policy budgets; incomplete results carry continuation or explicit coverage.

# Determinism

Pin input revisions and effective instants; order by scoped operation and immutable owner result. Do not use runtime wall-clock order as a business revision. Preserve historical editions after correction.

# Resource safety

Use safe Rust and checked arithmetic. Bound temporary buffers and locks; never hold a write lock through external work. Cancel at durable boundaries, and reconcile already-dispatched requests by original scoped ID.

# Errors

Distinguish InvalidInput, ScopeDenied, StaleRevision, Conflict, Unsupported and OutcomeUnknown. Surface qualified rejections separately from absent evidence or disconnected providers; report no confirmed effect until its owner receipt is known.

# Serialization

Use versioned serialization for scope, request ID, typed reference and receipt kind/edition. Carry exact quantities and explicit units, UTC instants with origin timezone where relevant, and stable IDs without lossy normalization. Preserve unknown separately from zero and absent.

# Testing

**Proposed; NotRun.** Partial cross-operator result. Release offer for eight cargo units: remote carrier accepts six, rejects one and provides no outcome for one. Preserve prior current custody for the two unaccepted units. Do not treat an integration acknowledgment or commercial settlement status as custody authority. In a synthetic composition fixture, import each previously qualified child (`availability_fact.rs`, `commercial_snapshot.rs`, `offering_reference.rs`, `price_reference.rs`) from the owner module and compare its typed scope with the declared evidence. A child missing or from an incompatible scope must not silently reappear via a sibling export. Observe no service calls or owner writes when importing this module.

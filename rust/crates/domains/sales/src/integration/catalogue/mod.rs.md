<!-- Src Integration Catalogue module boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns composition of the named catalogue module interfaces, including `offering_reference.rs`, `offering_snapshot.rs`, `price_request.rs`. The pinned owner design declares `src/integration/catalogue/mod.rs` at line 2026.

# Does not own

This file does not own another crate’s authority, runtime effects from module import, or implementation of its child modules.

# Invariants

Export stable approved interfaces for `offering_reference.rs`, `offering_snapshot.rs`, `price_request.rs`. Module registration must neither create records nor choose defaults for missing authorities. Treat requested, planned, owner-accepted and evidenced actual outcomes as distinct. Every match and write stays within authorized tenant, Book and operator scope. Expose each previously verified child interface only in its declared role: `offering_reference.rs`, `offering_snapshot.rs`, `price_request.rs`. Importing the group dispatches no work.

# Integration

~~~text
Sales facts and approved neighboring authorities
   ↓
Src Integration Catalogue module boundary
   ↓
authorized domain port and response reader
~~~

# Scalability

No semantic limit is imposed on valid Sales records. Page or stream at a pinned snapshot within caller policy budgets; incomplete results carry continuation or explicit coverage.

# Determinism

Pin input revisions and effective instants; order by operation and authoritative source revision. Do not use runtime wall-clock order as a business revision. Preserve historical editions after correction.

# Resource safety

Use safe Rust and checked arithmetic. Bound temporary buffers and locks; never hold a write lock through external work. Cancel at durable boundaries, and reconcile already-dispatched requests by original scoped ID.

# Errors

Distinguish InvalidInput, ScopeDenied, StaleRevision, Conflict, Unsupported and OutcomeUnknown. Surface qualified rejections separately from absent evidence or disconnected providers; report no confirmed effect until its owner receipt is known.

# Serialization

Use versioned serialization for scope, canonical request ID, independent authority receipt type and version. Carry exact quantities and explicit units, UTC instants with origin timezone where relevant, and stable IDs without lossy normalization. Preserve unknown separately from zero and absent.

# Testing

**Proposed; NotRun.** Independent recognition and settlement. Given ten ordered units, six accepted, an issued invoice for six and a local paid marker with no independently qualified settlement or posting receipt, display those independently. Do not recreate invoice on lost reply; use the original ID. An equal amount from unrelated Book cannot qualify. In a synthetic composition fixture, import each previously qualified child (`offering_reference.rs`, `offering_snapshot.rs`, `price_request.rs`) from the owner module and compare its typed scope with the declared evidence. A child missing or from an incompatible scope must not silently reappear via a sibling export. Observe no service calls or owner writes when importing this module.

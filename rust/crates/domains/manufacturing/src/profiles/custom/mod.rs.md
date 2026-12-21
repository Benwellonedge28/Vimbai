<!-- Src Profiles Custom module boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns composition of the named custom module interfaces, including `configure_to_order.rs`, `engineer_to_order.rs`, `make_to_order.rs`, `project_manufacturing.rs`. The pinned owner design declares `src/profiles/custom/mod.rs` at line 508.

# Does not own

This file does not own another crate’s authority, runtime effects from module import, or implementation of its child modules.

# Invariants

Export stable approved interfaces for `configure_to_order.rs`, `engineer_to_order.rs`, `make_to_order.rs`, `project_manufacturing.rs`. Module registration must neither create records nor choose defaults for missing authorities. Treat requested, planned, owner-accepted and evidenced actual outcomes as distinct. This contract is administrative software for ordinary civilian goods; no procedures, setpoints, process formulas, tool designs or device actuation are in scope. Every match and write stays within authorized tenant, Book and site scope. Expose each previously verified child interface only in its declared role: `configure_to_order.rs`, `engineer_to_order.rs`, `make_to_order.rs`, `project_manufacturing.rs`. Importing the group dispatches no work.

# Integration

~~~text
approved Book capabilities and civilian administrative configuration
   ↓
Src Profiles Custom module boundary
   ↓
shared Manufacturing record ports
~~~

# Scalability

No semantic limit is imposed on valid Manufacturing records. Page or stream at a pinned snapshot within caller policy budgets; incomplete results carry continuation or explicit coverage.

# Determinism

Pin input revisions and effective instants; order by Book and approved profile effective revision. Do not use runtime wall-clock order as a business revision. Preserve historical editions after correction.

# Resource safety

Use safe Rust and checked arithmetic. Bound temporary buffers and locks; never hold a write lock through external work. Cancel at durable boundaries, and reconcile already-dispatched requests by original scoped ID.

# Errors

Distinguish InvalidInput, ScopeDenied, StaleRevision, Conflict, Unsupported and OutcomeUnknown. Surface qualified rejections separately from absent evidence or disconnected providers; report no confirmed effect until its owner receipt is known.

# Serialization

Use versioned serialization for profile, site, Book, capability and authority edition. Carry exact quantities and explicit units, UTC instants with origin timezone where relevant, and stable IDs without lossy normalization. Preserve unknown separately from zero and absent.

# Testing

**Proposed; NotRun.** One administrative lifecycle. Exercise six Book contexts (Personal, Household, Community, Hustle, Sole Trader, Company). Keep scheduling proposals, observed delay and qualified availability distinct; same scope/state model, no profile-based grants. Lower assessed delay never overrides a held resource. In a synthetic composition fixture, import each previously qualified child (`configure_to_order.rs`, `engineer_to_order.rs`, `make_to_order.rs`, `project_manufacturing.rs`) from the owner module and compare its typed scope with the declared evidence. A child missing or from an incompatible scope must not silently reappear via a sibling export. Observe no service calls or owner writes when importing this module.

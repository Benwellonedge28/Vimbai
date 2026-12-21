<!-- Src Telematics Observations module boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns composition of the named observations module interfaces, including `distance.rs`, `odometer.rs`, `operating_hours.rs`. The pinned owner design declares `src/telematics/observations/mod.rs` at line 1741.

# Does not own

This file does not own another crate’s authority, runtime effects from module import, or implementation of its child modules.

# Invariants

Export stable approved interfaces for `battery_level.rs`, `distance.rs`, `fuel_level.rs`, `location.rs`, `odometer.rs`, `operating_hours.rs`, `resource_condition.rs`, `speed.rs`, `temperature.rs`. Module registration must neither create records nor choose defaults for missing authorities. Treat requested, planned, owner-accepted and evidenced actual outcomes as distinct. Every match and write stays within authorized tenant, Book and operator scope. Expose each previously verified child interface only in its declared role: `distance.rs`, `odometer.rs`, `operating_hours.rs`. Importing the group dispatches no work.

# Integration

~~~text
authorized read-only civilian sensor provider
   ↓
Src Telematics Observations module boundary
   ↓
condition, usage and tracking projections
~~~

# Scalability

No semantic limit is imposed on valid Transport records. Page or stream at a pinned snapshot within caller policy budgets; incomplete results carry continuation or explicit coverage.

# Determinism

Pin input revisions and effective instants; order by scope, epoch and source sequence. Do not use runtime wall-clock order as a business revision. Preserve historical editions after correction.

# Resource safety

Use safe Rust and checked arithmetic. Bound temporary buffers and locks; never hold a write lock through external work. Cancel at durable boundaries, and reconcile already-dispatched requests by original scoped ID.

# Errors

Distinguish InvalidInput, ScopeDenied, StaleRevision, Conflict, Unsupported and OutcomeUnknown. Surface qualified rejections separately from absent evidence or disconnected providers; report no confirmed effect until its owner receipt is known.

# Serialization

Use versioned serialization for installation epoch, signal ID, observed/received time, units and quality. Carry exact quantities and explicit units, UTC instants with origin timezone where relevant, and stable IDs without lossy normalization. Preserve unknown separately from zero and absent.

# Testing

**Proposed; NotRun.** Scope and delayed readings. Deduplicate the same device sequence from the same installation epoch; reject different content on the same key. Preserve late approved history without rolling back most recent valid view. Hide precise location from unrelated Book; missing samples yield coverage gap, not zero or normal. In a synthetic composition fixture, import each previously qualified child (`distance.rs`, `odometer.rs`, `operating_hours.rs`) from the owner module and compare its typed scope with the declared evidence. A child missing or from an incompatible scope must not silently reappear via a sibling export. Observe no service calls or owner writes when importing this module.

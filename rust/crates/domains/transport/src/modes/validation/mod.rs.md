<!-- Src Modes Validation module boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns composition of the named validation module interfaces, including `capability_validation.rs`, `constraint_validation.rs`, `resource_compatibility.rs`. The pinned owner design declares `src/modes/validation/mod.rs` at line 541.

# Does not own

This file does not own another crate’s authority, runtime effects from module import, or implementation of its child modules.

# Invariants

Export stable approved interfaces for `capability_validation.rs`, `constraint_validation.rs`, `resource_compatibility.rs`. Module registration must neither create records nor choose defaults for missing authorities. Treat requested, planned, owner-accepted and evidenced actual outcomes as distinct. Every match and write stays within authorized tenant, Book and operator scope. Expose each previously verified child interface only in its declared role: `capability_validation.rs`, `constraint_validation.rs`, `resource_compatibility.rs`. Importing the group dispatches no work.

# Integration

~~~text
approved profile/configuration owner
   ↓
Src Modes Validation module boundary
   ↓
service planner and validator
~~~

# Scalability

No semantic limit is imposed on valid Transport records. Page or stream at a pinned snapshot within caller policy budgets; incomplete results carry continuation or explicit coverage.

# Determinism

Pin input revisions and effective instants; order by mode ID, effective time and edition. Do not use runtime wall-clock order as a business revision. Preserve historical editions after correction.

# Resource safety

Use safe Rust and checked arithmetic. Bound temporary buffers and locks; never hold a write lock through external work. Cancel at durable boundaries, and reconcile already-dispatched requests by original scoped ID.

# Errors

Distinguish InvalidInput, ScopeDenied, StaleRevision, Conflict, Unsupported and OutcomeUnknown. Surface qualified rejections separately from absent evidence or disconnected providers; report no confirmed effect until its owner receipt is known.

# Serialization

Use versioned serialization for mode ID, configuration edition, capability and constraint status. Carry exact quantities and explicit units, UTC instants with origin timezone where relevant, and stable IDs without lossy normalization. Preserve unknown separately from zero and absent.

# Testing

**Proposed; NotRun.** Unknown capability and unsupported configuration. Define a civilian service requiring an approved accessibility capability. Give the resource an unknown, then an incompatible, then a qualified supported result. Only the third can feed a candidate; none creates a booking. Reject unknown mandatory schema majors and mixed-unit capacity without a qualified conversion. In a synthetic composition fixture, import each previously qualified child (`capability_validation.rs`, `constraint_validation.rs`, `resource_compatibility.rs`) from the owner module and compare its typed scope with the declared evidence. A child missing or from an incompatible scope must not silently reappear via a sibling export. Observe no service calls or owner writes when importing this module.

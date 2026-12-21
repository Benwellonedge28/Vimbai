<!-- Src Operational Units module boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns composition of the named operational units module interfaces, including `capacity_reference.rs`, `operating_schedule_reference.rs`, `operational_assignment.rs`, `operational_dependency.rs`, `operational_scope.rs`, `operational_unit.rs`, `service_requirement.rs`, `verification.rs`. The pinned owner design declares `src/operational_units/mod.rs` at line 1161.

# Does not own

This file does not own another crate’s authority, runtime effects from module import, or implementation of its child modules.

# Invariants

Export stable approved interfaces for `capacity_reference.rs`, `operating_schedule_reference.rs`, `operational_assignment.rs`, `operational_dependency.rs`, `operational_scope.rs`, `operational_unit.rs`, `service_requirement.rs`, `verification.rs`. Module registration must neither create records nor choose defaults for missing authorities. Treat requested, planned, owner-accepted and evidenced actual outcomes as distinct. Authority assigned for one purpose, action and effective version cannot confer unrelated rights. Every match and write stays within authorized tenant, Book and organizational scope. Expose each previously verified child interface only in its declared role: `capacity_reference.rs`, `operating_schedule_reference.rs`, `operational_assignment.rs`, `operational_dependency.rs`, `operational_scope.rs`, `operational_unit.rs`, `service_requirement.rs`, `verification.rs`. Importing the group dispatches no work.

# Integration

~~~text
approved operational mandate and capacity owners
   ↓
Src Operational Units module boundary
   ↓
operational coverage and coordination readers
~~~

# Scalability

No semantic limit is imposed on valid Departmental records. Page or stream at a pinned snapshot within caller policy budgets; incomplete results carry continuation or explicit coverage.

# Determinism

Pin input revisions and effective instants; order by unit and qualified evidence version. Do not use runtime wall-clock order as a business revision. Preserve historical editions after correction.

# Resource safety

Use safe Rust and checked arithmetic. Bound temporary buffers and locks; never hold a write lock through external work. Cancel at durable boundaries, and reconcile already-dispatched requests by original scoped ID.

# Errors

Distinguish InvalidInput, ScopeDenied, StaleRevision, Conflict, Unsupported and OutcomeUnknown. Surface qualified rejections separately from absent evidence or disconnected providers; report no confirmed effect until its owner receipt is known.

# Serialization

Use versioned serialization for unit, date scope, field and independent qualifications. Carry exact quantities and explicit units, UTC instants with origin timezone where relevant, and stable IDs without lossy normalization. Preserve unknown separately from zero and absent.

# Testing

**Proposed; NotRun.** Matrix reporting versus hierarchy. Functional oversight links two departments while their operational containment stays acyclic. Reject proposed structural cycle, allow a separately qualified cross-functional relation without new grants, and keep previous reporting snapshot after reparenting. In a synthetic composition fixture, import each previously qualified child (`capacity_reference.rs`, `operating_schedule_reference.rs`, `operational_assignment.rs`, `operational_dependency.rs`, `operational_scope.rs`, `operational_unit.rs`, `service_requirement.rs`, `verification.rs`) from the owner module and compare its typed scope with the declared evidence. A child missing or from an incompatible scope must not silently reappear via a sibling export. Observe no service calls or owner writes when importing this module.

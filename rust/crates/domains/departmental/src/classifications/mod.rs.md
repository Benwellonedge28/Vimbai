<!-- Src Classifications module boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns composition of the named classifications module interfaces, including `department_classification.rs`, `functional_classification.rs`, `management_classification.rs`, `operational_classification.rs`, `organisational_unit_classification.rs`, `relationship_classification.rs`, `responsibility_classification.rs`, `service_classification.rs`, `validation.rs`. The pinned owner design declares `src/classifications/mod.rs` at line 597.

# Does not own

This file does not own another crate’s authority, runtime effects from module import, or implementation of its child modules.

# Invariants

Export stable approved interfaces for `department_classification.rs`, `functional_classification.rs`, `management_classification.rs`, `operational_classification.rs`, `organisational_unit_classification.rs`, `relationship_classification.rs`, `responsibility_classification.rs`, `service_classification.rs`, `validation.rs`. Module registration must neither create records nor choose defaults for missing authorities. Treat requested, planned, owner-accepted and evidenced actual outcomes as distinct. Authority assigned for one purpose, action and effective version cannot confer unrelated rights. Every match and write stays within authorized tenant, Book and organizational scope. Expose each previously verified child interface only in its declared role: `department_classification.rs`, `functional_classification.rs`, `management_classification.rs`, `operational_classification.rs`, `organisational_unit_classification.rs`, `relationship_classification.rs`, `responsibility_classification.rs`, `service_classification.rs`, `validation.rs`. Importing the group dispatches no work.

# Integration

~~~text
approved taxonomy owner and qualified references
   ↓
Src Classifications module boundary
   ↓
structured reporting and policy selection
~~~

# Scalability

No semantic limit is imposed on valid Departmental records. Page or stream at a pinned snapshot within caller policy budgets; incomplete results carry continuation or explicit coverage.

# Determinism

Pin input revisions and effective instants; order by approved vocabulary ID and revision. Do not use runtime wall-clock order as a business revision. Preserve historical editions after correction.

# Resource safety

Use safe Rust and checked arithmetic. Bound temporary buffers and locks; never hold a write lock through external work. Cancel at durable boundaries, and reconcile already-dispatched requests by original scoped ID.

# Errors

Distinguish InvalidInput, ScopeDenied, StaleRevision, Conflict, Unsupported and OutcomeUnknown. Surface qualified rejections separately from absent evidence or disconnected providers; report no confirmed effect until its owner receipt is known.

# Serialization

Use versioned serialization for taxonomy, kind, value, effective period and edition. Carry exact quantities and explicit units, UTC instants with origin timezone where relevant, and stable IDs without lossy normalization. Preserve unknown separately from zero and absent.

# Testing

**Proposed; NotRun.** Matrix reporting versus hierarchy. Functional oversight links two departments while their operational containment stays acyclic. Reject proposed structural cycle, allow a separately qualified cross-functional relation without new grants, and keep previous reporting snapshot after reparenting. In a synthetic composition fixture, import each previously qualified child (`department_classification.rs`, `functional_classification.rs`, `management_classification.rs`, `operational_classification.rs`, `organisational_unit_classification.rs`, `relationship_classification.rs`, `responsibility_classification.rs`, `service_classification.rs`, `validation.rs`) from the owner module and compare its typed scope with the declared evidence. A child missing or from an incompatible scope must not silently reappear via a sibling export. Observe no service calls or owner writes when importing this module.

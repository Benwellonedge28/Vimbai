<!-- Src Registry module boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns composition of the named registry module interfaces, including `code_namespace.rs`, `code_uniqueness.rs`, `department_registry.rs`, `duplicate_detection.rs`, `external_identifier.rs`, `historical_alias.rs`, `identity_resolution.rs`, `registration.rs`, `registration_validation.rs`, `registry_history.rs`, `registry_search.rs`, `verification.rs`. The pinned owner design declares `src/registry/mod.rs` at line 649.

# Does not own

This file does not own another crate’s authority, runtime effects from module import, or implementation of its child modules.

# Invariants

Export stable approved interfaces for `code_namespace.rs`, `code_uniqueness.rs`, `department_registry.rs`, `duplicate_detection.rs`, `external_identifier.rs`, `historical_alias.rs`, `identity_resolution.rs`, `registration.rs`, `registration_validation.rs`, `registry_history.rs`, `registry_search.rs`, `verification.rs`. Module registration must neither create records nor choose defaults for missing authorities. Treat requested, planned, owner-accepted and evidenced actual outcomes as distinct. Authority assigned for one purpose, action and effective version cannot confer unrelated rights. Every match and write stays within authorized tenant, Book and organizational scope. Expose each previously verified child interface only in its declared role: `code_namespace.rs`, `code_uniqueness.rs`, `department_registry.rs`, `duplicate_detection.rs`, `external_identifier.rs`, `historical_alias.rs`, `identity_resolution.rs`, `registration.rs`, `registration_validation.rs`, `registry_history.rs`, `registry_search.rs`, `verification.rs`. Importing the group dispatches no work.

# Integration

~~~text
approved Departmental registration and identity mappings
   ↓
Src Registry module boundary
   ↓
authorized department registries and historical reads
~~~

# Scalability

No semantic limit is imposed on valid Departmental records. Page or stream at a pinned snapshot within caller policy budgets; incomplete results carry continuation or explicit coverage.

# Determinism

Pin input revisions and effective instants; order by namespace, stable ID and accepted version. Do not use runtime wall-clock order as a business revision. Preserve historical editions after correction.

# Resource safety

Use safe Rust and checked arithmetic. Bound temporary buffers and locks; never hold a write lock through external work. Cancel at durable boundaries, and reconcile already-dispatched requests by original scoped ID.

# Errors

Distinguish InvalidInput, ScopeDenied, StaleRevision, Conflict, Unsupported and OutcomeUnknown. Surface qualified rejections separately from absent evidence or disconnected providers; report no confirmed effect until its owner receipt is known.

# Serialization

Use versioned serialization for canonical department, aliases, effective dates and revision. Carry exact quantities and explicit units, UTC instants with origin timezone where relevant, and stable IDs without lossy normalization. Preserve unknown separately from zero and absent.

# Testing

**Proposed; NotRun.** Preserve department ID and recheck scope. Rename a department with active historical reports. Resolve original old-name alias at recorded interval while keeping one canonical ID. A second department with same code in another legal entity remains separate; among six Book contexts profile alone cannot read, mutate or grant membership. In a synthetic composition fixture, import each previously qualified child (`code_namespace.rs`, `code_uniqueness.rs`, `department_registry.rs`, `duplicate_detection.rs`, `external_identifier.rs`, `historical_alias.rs`, `identity_resolution.rs`, `registration.rs`, `registration_validation.rs`, `registry_history.rs`, `registry_search.rs`, `verification.rs`) from the owner module and compare its typed scope with the declared evidence. A child missing or from an incompatible scope must not silently reappear via a sibling export. Observe no service calls or owner writes when importing this module.

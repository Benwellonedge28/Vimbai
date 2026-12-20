<!-- Src Responsibility Dimensions composition boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns the src responsibility dimensions module surface and declared child composition, including `dimension_applicability.rs`, `dimension_assignment.rs`, `dimension_combination.rs`, `dimension_definition.rs`, `dimension_hierarchy.rs`, `dimension_identity.rs`, `dimension_mapping.rs`, `dimension_revision.rs`, `dimension_validity.rs`, `dimension_value.rs`, `historical_dimension.rs`, `verification.rs`. The pinned owner design declares `src/responsibility_dimensions/mod.rs` at line 957.

# Does not own

This file does not own reinterpreting child records, system-wide authority, or external effects on import.

# Invariants

Export stable approved interfaces for `dimension_applicability.rs`, `dimension_assignment.rs`, `dimension_combination.rs`, `dimension_definition.rs`, `dimension_hierarchy.rs`, `dimension_identity.rs`, `dimension_mapping.rs`, `dimension_revision.rs`, `dimension_validity.rs`, `dimension_value.rs`, `historical_dimension.rs`, `verification.rs`. Module registration must neither create records nor choose defaults for missing authorities. Treat requested, planned, owner-accepted and evidenced actual outcomes as distinct. Authority assigned for one purpose, action and effective version cannot confer unrelated rights. Every match and write stays within authorized tenant, Book and organizational scope. Keep the previously verified interfaces `dimension_applicability.rs`, `dimension_assignment.rs`, `dimension_combination.rs`, `dimension_definition.rs`, `dimension_hierarchy.rs`, `dimension_identity.rs`, `dimension_mapping.rs`, `dimension_revision.rs`, `dimension_validity.rs`, `dimension_value.rs`, `historical_dimension.rs`, `verification.rs` in their declared ownership scopes. Composition does not itself apply a business effect.

# Integration

~~~text
approved reporting rules and Accounting evidence owners
   ↓
Src Responsibility Dimensions composition boundary
   ↓
responsibility reporting and qualified requests
~~~

# Scalability

No semantic limit is imposed on valid Departmental records. Page or stream at a pinned snapshot within caller policy budgets; incomplete results carry continuation or explicit coverage.

# Determinism

Pin input revisions and effective instants; order by qualified dimension and edition. Do not use runtime wall-clock order as a business revision. Preserve historical editions after correction.

# Resource safety

Use safe Rust and checked arithmetic. Bound temporary buffers and locks; never hold a write lock through external work. Cancel at durable boundaries, and reconcile already-dispatched requests by original scoped ID.

# Errors

Distinguish InvalidInput, ScopeDenied, StaleRevision, Conflict, Unsupported and OutcomeUnknown. Surface qualified rejections separately from absent evidence or disconnected providers; report no confirmed effect until its owner receipt is known.

# Serialization

Use versioned serialization for dimension, value, effective scope and mapping version. Carry exact quantities and explicit units, UTC instants with origin timezone where relevant, and stable IDs without lossy normalization. Preserve unknown separately from zero and absent.

# Testing

**Proposed; NotRun.** Historical accounting dimensions. Map one qualified department to different authorised accounting dimensions before/after a date. Old transactions retain their posted dimension. Current structure or renamed manager can't reclassify past journals; unknown dimension mapping blocks new requests explicitly. Exercise the composition with the verified neighboring interfaces `dimension_applicability.rs`, `dimension_assignment.rs`, `dimension_combination.rs`, `dimension_definition.rs`, `dimension_hierarchy.rs`, `dimension_identity.rs`, `dimension_mapping.rs`, `dimension_revision.rs`, `dimension_validity.rs`, `dimension_value.rs`, `historical_dimension.rs`, `verification.rs`. Omit one required child from the synthetic manifest to verify explicit incomplete composition; the remaining children must preserve their own contracts and no external effect occurs.

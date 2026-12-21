<!-- Src Financial Dimensions composition boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns the src financial dimensions module surface and declared child composition, including `account_reference.rs`, `chart_mapping_reference.rs`, `department_dimension.rs`, `dimension_combination_validation.rs`, `dimension_validity.rs`, `financial_dimension_assignment.rs`, `historical_mapping.rs`, `responsibility_centre_dimension.rs`, `transaction_dimension_requirement.rs`, `verification.rs`. The pinned owner design declares `src/financial_dimensions/mod.rs` at line 1911.

# Does not own

This file does not own reinterpreting child records, system-wide authority, or external effects on import.

# Invariants

Export stable approved interfaces for `account_reference.rs`, `chart_mapping_reference.rs`, `department_dimension.rs`, `dimension_combination_validation.rs`, `dimension_validity.rs`, `financial_dimension_assignment.rs`, `historical_mapping.rs`, `responsibility_centre_dimension.rs`, `transaction_dimension_requirement.rs`, `verification.rs`. Module registration must neither create records nor choose defaults for missing authorities. Treat requested, planned, owner-accepted and evidenced actual outcomes as distinct. Authority assigned for one purpose, action and effective version cannot confer unrelated rights. Every match and write stays within authorized tenant, Book and organizational scope. Keep the previously verified interfaces `account_reference.rs`, `chart_mapping_reference.rs`, `department_dimension.rs`, `dimension_combination_validation.rs`, `dimension_validity.rs`, `financial_dimension_assignment.rs`, `historical_mapping.rs`, `responsibility_centre_dimension.rs`, `transaction_dimension_requirement.rs`, `verification.rs` in their declared ownership scopes. Composition does not itself apply a business effect.

# Integration

~~~text
approved Accounting and department mapping owners
   ↓
Src Financial Dimensions composition boundary
   ↓
historical and current financial scope readers
~~~

# Scalability

No semantic limit is imposed on valid Departmental records. Page or stream at a pinned snapshot within caller policy budgets; incomplete results carry continuation or explicit coverage.

# Determinism

Pin input revisions and effective instants; order by mapping edition and historical cutoff. Do not use runtime wall-clock order as a business revision. Preserve historical editions after correction.

# Resource safety

Use safe Rust and checked arithmetic. Bound temporary buffers and locks; never hold a write lock through external work. Cancel at durable boundaries, and reconcile already-dispatched requests by original scoped ID.

# Errors

Distinguish InvalidInput, ScopeDenied, StaleRevision, Conflict, Unsupported and OutcomeUnknown. Surface qualified rejections separately from absent evidence or disconnected providers; report no confirmed effect until its owner receipt is known.

# Serialization

Use versioned serialization for qualified mapping, account, centre and effective dates. Carry exact quantities and explicit units, UTC instants with origin timezone where relevant, and stable IDs without lossy normalization. Preserve unknown separately from zero and absent.

# Testing

**Proposed; NotRun.** Historical accounting dimensions. Map one qualified department to different authorised accounting dimensions before/after a date. Old transactions retain their posted dimension. Current structure or renamed manager can't reclassify past journals; unknown dimension mapping blocks new requests explicitly. Exercise the composition with the verified neighboring interfaces `account_reference.rs`, `chart_mapping_reference.rs`, `department_dimension.rs`, `dimension_combination_validation.rs`, `dimension_validity.rs`, `financial_dimension_assignment.rs`, `historical_mapping.rs`, `responsibility_centre_dimension.rs`, `transaction_dimension_requirement.rs`, `verification.rs`. Omit one required child from the synthetic manifest to verify explicit incomplete composition; the remaining children must preserve their own contracts and no external effect occurs.

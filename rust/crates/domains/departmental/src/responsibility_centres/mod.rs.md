<!-- Src Responsibility Centres interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `accountable_manager.rs`, `centre_activation.rs`, `centre_assignment.rs`, `centre_classification.rs`, `centre_identity.rs`, `centre_retirement.rs`, `centre_revision.rs`, `controllability_policy.rs`, `financial_dimension_reference.rs`, `responsibility_centre.rs`, `responsibility_scope.rs`, `verification.rs`. The pinned owner design declares `src/responsibility_centres/mod.rs` at line 924.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Export stable approved interfaces for `accountable_manager.rs`, `centre_activation.rs`, `centre_assignment.rs`, `centre_classification.rs`, `centre_identity.rs`, `centre_retirement.rs`, `centre_revision.rs`, `controllability_policy.rs`, `financial_dimension_reference.rs`, `responsibility_centre.rs`, `responsibility_scope.rs`, `verification.rs`. Module registration must neither create records nor choose defaults for missing authorities. Treat requested, planned, owner-accepted and evidenced actual outcomes as distinct. Authority assigned for one purpose, action and effective version cannot confer unrelated rights. Every match and write stays within authorized tenant, Book and organizational scope. Verify the declared composition of these previously qualified child contracts: `accountable_manager.rs`, `centre_activation.rs`, `centre_assignment.rs`, `centre_classification.rs`, `centre_identity.rs`, `centre_retirement.rs`, `centre_revision.rs`, `controllability_policy.rs`, `financial_dimension_reference.rs`, `responsibility_centre.rs`, `responsibility_scope.rs`, `verification.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
governed roles and qualified dimensions
   ↓
Src Responsibility Centres interface composition
   ↓
centre identity and responsibility projections
~~~

# Scalability

No semantic limit is imposed on valid Departmental records. Page or stream at a pinned snapshot within caller policy budgets; incomplete results carry continuation or explicit coverage.

# Determinism

Pin input revisions and effective instants; order by centre ID and approved edition. Do not use runtime wall-clock order as a business revision. Preserve historical editions after correction.

# Resource safety

Use safe Rust and checked arithmetic. Bound temporary buffers and locks; never hold a write lock through external work. Cancel at durable boundaries, and reconcile already-dispatched requests by original scoped ID.

# Errors

Distinguish InvalidInput, ScopeDenied, StaleRevision, Conflict, Unsupported and OutcomeUnknown. Surface qualified rejections separately from absent evidence or disconnected providers; report no confirmed effect until its owner receipt is known.

# Serialization

Use versioned serialization for centre type, scope, owning roles and revision. Carry exact quantities and explicit units, UTC instants with origin timezone where relevant, and stable IDs without lossy normalization. Preserve unknown separately from zero and absent.

# Testing

**Proposed; NotRun.** Historical accounting dimensions. Map one qualified department to different authorised accounting dimensions before/after a date. Old transactions retain their posted dimension. Current structure or renamed manager can't reclassify past journals; unknown dimension mapping blocks new requests explicitly. For this module, compare closure over `accountable_manager.rs`, `centre_activation.rs`, `centre_assignment.rs`, `centre_classification.rs`, `centre_identity.rs`, `centre_retirement.rs`, `centre_revision.rs`, `controllability_policy.rs`, `financial_dimension_reference.rs`, `responsibility_centre.rs`, `responsibility_scope.rs`, `verification.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.

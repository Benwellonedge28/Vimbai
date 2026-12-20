<!-- Src Classifications module boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns composition of the named classifications module interfaces, including `accounting_classification_reference.rs`, `acquisition_classification.rs`, `commercial_classification.rs`, `expenditure_reference.rs`, `purpose_classification.rs`, `resource_classification.rs`, `validation.rs`. The pinned owner design declares `src/classifications/mod.rs` at line 591.

# Does not own

This file does not own another crate’s authority, runtime effects from module import, or implementation of its child modules.

# Invariants

Export stable approved interfaces for `accounting_classification_reference.rs`, `acquisition_classification.rs`, `commercial_classification.rs`, `expenditure_reference.rs`, `purpose_classification.rs`, `resource_classification.rs`, `settlement_classification.rs`, `validation.rs`. Module registration must neither create records nor choose defaults for missing authorities. Treat requested, planned, owner-accepted and evidenced actual outcomes as distinct. Every match and write stays within authorized tenant, Book and operator scope. Expose each previously verified child interface only in its declared role: `accounting_classification_reference.rs`, `acquisition_classification.rs`, `commercial_classification.rs`, `expenditure_reference.rs`, `purpose_classification.rs`, `resource_classification.rs`, `validation.rs`. Importing the group dispatches no work.

# Integration

~~~text
approved commercial and financial taxonomy owners
   ↓
Src Classifications module boundary
   ↓
qualified purchase metadata readers
~~~

# Scalability

No semantic limit is imposed on valid Purchases records. Page or stream at a pinned snapshot within caller policy budgets; incomplete results carry continuation or explicit coverage.

# Determinism

Pin input revisions and effective instants; order by class owner, applicable cutoff and edition. Do not use runtime wall-clock order as a business revision. Preserve historical editions after correction.

# Resource safety

Use safe Rust and checked arithmetic. Bound temporary buffers and locks; never hold a write lock through external work. Cancel at durable boundaries, and reconcile already-dispatched requests by original scoped ID.

# Errors

Distinguish InvalidInput, ScopeDenied, StaleRevision, Conflict, Unsupported and OutcomeUnknown. Surface qualified rejections separately from absent evidence or disconnected providers; report no confirmed effect until its owner receipt is known.

# Serialization

Use versioned serialization for classification type, issuer, scope and exact edition. Carry exact quantities and explicit units, UTC instants with origin timezone where relevant, and stable IDs without lossy normalization. Preserve unknown separately from zero and absent.

# Testing

**Proposed; NotRun.** Asset and digital classification. Goods arrival and received supplier document interact with physical asset registration or digital access issuance. Qualified register entry does not prove commissioning or capitalization; login/invoice does not prove licence grant. Require competent authorization, original purchase scope and correct evidence edition. In a synthetic composition fixture, import each previously qualified child (`accounting_classification_reference.rs`, `acquisition_classification.rs`, `commercial_classification.rs`, `expenditure_reference.rs`, `purpose_classification.rs`, `resource_classification.rs`, `validation.rs`) from the owner module and compare its typed scope with the declared evidence. A child missing or from an incompatible scope must not silently reappear via a sibling export. Observe no service calls or owner writes when importing this module.

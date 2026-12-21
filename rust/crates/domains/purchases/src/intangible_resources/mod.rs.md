<!-- Src Intangible Resources module boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns composition of the named intangible resources module interfaces, including `access_period.rs`, `contractual_right_reference.rs`, `intangible_acquisition.rs`, `intellectual_property_reference.rs`, `recognition_evidence.rs`, `reconciliation.rs`, `software_reference.rs`. The pinned owner design declares `src/intangible_resources/mod.rs` at line 932.

# Does not own

This file does not own another crate’s authority, runtime effects from module import, or implementation of its child modules.

# Invariants

Export stable approved interfaces for `access_period.rs`, `contractual_right_reference.rs`, `intangible_acquisition.rs`, `intellectual_property_reference.rs`, `licence_reference.rs`, `recognition_evidence.rs`, `reconciliation.rs`, `software_reference.rs`. Module registration must neither create records nor choose defaults for missing authorities. Treat requested, planned, owner-accepted and evidenced actual outcomes as distinct. Every match and write stays within authorized tenant, Book and operator scope. Expose each previously verified child interface only in its declared role: `access_period.rs`, `contractual_right_reference.rs`, `intangible_acquisition.rs`, `intellectual_property_reference.rs`, `recognition_evidence.rs`, `reconciliation.rs`, `software_reference.rs`. Importing the group dispatches no work.

# Integration

~~~text
approved right/licence owners and Accounting
   ↓
Src Intangible Resources module boundary
   ↓
acquisition evidence and recognition review
~~~

# Scalability

No semantic limit is imposed on valid Purchases records. Page or stream at a pinned snapshot within caller policy budgets; incomplete results carry continuation or explicit coverage.

# Determinism

Pin input revisions and effective instants; order by right and accepted decision version. Do not use runtime wall-clock order as a business revision. Preserve historical editions after correction.

# Resource safety

Use safe Rust and checked arithmetic. Bound temporary buffers and locks; never hold a write lock through external work. Cancel at durable boundaries, and reconcile already-dispatched requests by original scoped ID.

# Errors

Distinguish InvalidInput, ScopeDenied, StaleRevision, Conflict, Unsupported and OutcomeUnknown. Surface qualified rejections separately from absent evidence or disconnected providers; report no confirmed effect until its owner receipt is known.

# Serialization

Use versioned serialization for rights scope/date, access state and receipt references. Carry exact quantities and explicit units, UTC instants with origin timezone where relevant, and stable IDs without lossy normalization. Preserve unknown separately from zero and absent.

# Testing

**Proposed; NotRun.** Asset and digital classification. Goods arrival and received supplier document interact with physical asset registration or digital access issuance. Qualified register entry does not prove commissioning or capitalization; login/invoice does not prove licence grant. Require competent authorization, original purchase scope and correct evidence edition. In a synthetic composition fixture, import each previously qualified child (`access_period.rs`, `contractual_right_reference.rs`, `intangible_acquisition.rs`, `intellectual_property_reference.rs`, `recognition_evidence.rs`, `reconciliation.rs`, `software_reference.rs`) from the owner module and compare its typed scope with the declared evidence. A child missing or from an incompatible scope must not silently reappear via a sibling export. Observe no service calls or owner writes when importing this module.

<!-- Src Evidence module boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns composition of the named evidence module interfaces, including `acceptance_evidence.rs`, `acquisition_evidence.rs`, `approval_evidence.rs`, `correction_evidence.rs`, `document_evidence.rs`, `evidence_reference.rs`, `integrity_reference.rs`, `matching_evidence.rs`, `price_evidence.rs`, `provenance.rs`, `quantity_evidence.rs`, `receipt_evidence.rs`, `supplier_evidence.rs`, `verification.rs`. The pinned owner design declares `src/evidence/mod.rs` at line 2117.

# Does not own

This file does not own another crate’s authority, runtime effects from module import, or implementation of its child modules.

# Invariants

Export stable approved interfaces for `acceptance_evidence.rs`, `acquisition_evidence.rs`, `approval_evidence.rs`, `correction_evidence.rs`, `document_evidence.rs`, `evidence_reference.rs`, `integrity_reference.rs`, `matching_evidence.rs`, `price_evidence.rs`, `provenance.rs`, `quantity_evidence.rs`, `receipt_evidence.rs`, `settlement_evidence.rs`, `supplier_evidence.rs`, `verification.rs`. Module registration must neither create records nor choose defaults for missing authorities. Treat requested, planned, owner-accepted and evidenced actual outcomes as distinct. Every match and write stays within authorized tenant, Book and operator scope. Expose each previously verified child interface only in its declared role: `acceptance_evidence.rs`, `acquisition_evidence.rs`, `approval_evidence.rs`, `correction_evidence.rs`, `document_evidence.rs`, `evidence_reference.rs`, `integrity_reference.rs`, `matching_evidence.rs`, `price_evidence.rs`, `provenance.rs`, `quantity_evidence.rs`, `receipt_evidence.rs`, `supplier_evidence.rs`, `verification.rs`. Importing the group dispatches no work.

# Integration

~~~text
approved authority or reviewed original records
   ↓
Src Evidence module boundary
   ↓
purchase verification and reconciliation
~~~

# Scalability

No semantic limit is imposed on valid Purchases records. Page or stream at a pinned snapshot within caller policy budgets; incomplete results carry continuation or explicit coverage.

# Determinism

Pin input revisions and effective instants; order by evidence kind and owner revision. Do not use runtime wall-clock order as a business revision. Preserve historical editions after correction.

# Resource safety

Use safe Rust and checked arithmetic. Bound temporary buffers and locks; never hold a write lock through external work. Cancel at durable boundaries, and reconcile already-dispatched requests by original scoped ID.

# Errors

Distinguish InvalidInput, ScopeDenied, StaleRevision, Conflict, Unsupported and OutcomeUnknown. Surface qualified rejections separately from absent evidence or disconnected providers; report no confirmed effect until its owner receipt is known.

# Serialization

Use versioned serialization for identity, kind, scope, immutable revision and qualification state. Carry exact quantities and explicit units, UTC instants with origin timezone where relevant, and stable IDs without lossy normalization. Preserve unknown separately from zero and absent.

# Testing

**Proposed; NotRun.** Independent tax and evidence scope. Receive qualifying source invoice but missing tax decision and unqualified recycled-content statement. Keep tax and environmental dispositions unknown. Verify a document digest but wrong supplier scope; deny binding despite byte integrity and do not expose unrelated documents. In a synthetic composition fixture, import each previously qualified child (`acceptance_evidence.rs`, `acquisition_evidence.rs`, `approval_evidence.rs`, `correction_evidence.rs`, `document_evidence.rs`, `evidence_reference.rs`, `integrity_reference.rs`, `matching_evidence.rs`, `price_evidence.rs`, `provenance.rs`, `quantity_evidence.rs`, `receipt_evidence.rs`, `supplier_evidence.rs`, `verification.rs`) from the owner module and compare its typed scope with the declared evidence. A child missing or from an incompatible scope must not silently reappear via a sibling export. Observe no service calls or owner writes when importing this module.

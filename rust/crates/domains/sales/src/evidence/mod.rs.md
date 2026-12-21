<!-- Src Evidence module boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns composition of the named evidence module interfaces, including `acceptance_evidence.rs`, `agreement_evidence.rs`, `approval_evidence.rs`, `chronology.rs`, `customer_evidence.rs`, `delivery_evidence.rs`, `enquiry_evidence.rs`, `evidence_reference.rs`, `fulfilment_evidence.rs`, `invoice_reference.rs`, `offer_acceptance_evidence.rs`, `order_evidence.rs`, `price_evidence.rs`, `quotation_evidence.rs`, `recognition_reference.rs`, `reservation_evidence.rs`, `return_evidence.rs`, `verification.rs`. The pinned owner design declares `src/evidence/mod.rs` at line 1988.

# Does not own

This file does not own another crate’s authority, runtime effects from module import, or implementation of its child modules.

# Invariants

Export stable approved interfaces for `acceptance_evidence.rs`, `agreement_evidence.rs`, `approval_evidence.rs`, `chronology.rs`, `customer_evidence.rs`, `delivery_evidence.rs`, `enquiry_evidence.rs`, `evidence_reference.rs`, `fulfilment_evidence.rs`, `invoice_reference.rs`, `offer_acceptance_evidence.rs`, `order_evidence.rs`, `price_evidence.rs`, `quotation_evidence.rs`, `recognition_reference.rs`, `reservation_evidence.rs`, `return_evidence.rs`, `settlement_reference.rs`, `verification.rs`. Module registration must neither create records nor choose defaults for missing authorities. Treat requested, planned, owner-accepted and evidenced actual outcomes as distinct. Every match and write stays within authorized tenant, Book and operator scope. Expose each previously verified child interface only in its declared role: `acceptance_evidence.rs`, `agreement_evidence.rs`, `approval_evidence.rs`, `chronology.rs`, `customer_evidence.rs`, `delivery_evidence.rs`, `enquiry_evidence.rs`, `evidence_reference.rs`, `fulfilment_evidence.rs`, `invoice_reference.rs`, `offer_acceptance_evidence.rs`, `order_evidence.rs`, `price_evidence.rs`, `quotation_evidence.rs`, `recognition_reference.rs`, `reservation_evidence.rs`, `return_evidence.rs`, `verification.rs`. Importing the group dispatches no work.

# Integration

~~~text
approved owner receipts and authorized records
   ↓
Src Evidence module boundary
   ↓
Sales lifecycle and reconciliation
~~~

# Scalability

No semantic limit is imposed on valid Sales records. Page or stream at a pinned snapshot within caller policy budgets; incomplete results carry continuation or explicit coverage.

# Determinism

Pin input revisions and effective instants; order by evidence kind and immutable source version. Do not use runtime wall-clock order as a business revision. Preserve historical editions after correction.

# Resource safety

Use safe Rust and checked arithmetic. Bound temporary buffers and locks; never hold a write lock through external work. Cancel at durable boundaries, and reconcile already-dispatched requests by original scoped ID.

# Errors

Distinguish InvalidInput, ScopeDenied, StaleRevision, Conflict, Unsupported and OutcomeUnknown. Surface qualified rejections separately from absent evidence or disconnected providers; report no confirmed effect until its owner receipt is known.

# Serialization

Use versioned serialization for scoped object/line, source ID, kind, version and verification state. Carry exact quantities and explicit units, UTC instants with origin timezone where relevant, and stable IDs without lossy normalization. Preserve unknown separately from zero and absent.

# Testing

**Proposed; NotRun.** Independent recognition and settlement. Given ten ordered units, six accepted, an issued invoice for six and a local paid marker with no independently qualified settlement or posting receipt, display those independently. Do not recreate invoice on lost reply; use the original ID. An equal amount from unrelated Book cannot qualify. In a synthetic composition fixture, import each previously qualified child (`acceptance_evidence.rs`, `agreement_evidence.rs`, `approval_evidence.rs`, `chronology.rs`, `customer_evidence.rs`, `delivery_evidence.rs`, `enquiry_evidence.rs`, `evidence_reference.rs`, `fulfilment_evidence.rs`, `invoice_reference.rs`, `offer_acceptance_evidence.rs`, `order_evidence.rs`, `price_evidence.rs`, `quotation_evidence.rs`, `recognition_reference.rs`, `reservation_evidence.rs`, `return_evidence.rs`, `verification.rs`) from the owner module and compare its typed scope with the declared evidence. A child missing or from an incompatible scope must not silently reappear via a sibling export. Observe no service calls or owner writes when importing this module.

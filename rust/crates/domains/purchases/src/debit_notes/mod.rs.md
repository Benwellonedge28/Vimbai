<!-- Src Debit Notes module boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns composition of the named debit notes module interfaces, including `debit_note_reference.rs`, `debit_note_request.rs`, `financial_effect_reference.rs`, `original_document_reference.rs`, `overcharge_evidence.rs`, `quantity_adjustment_evidence.rs`, `reconciliation.rs`, `return_evidence.rs`, `supplier_acknowledgement.rs`. The pinned owner design declares `src/debit_notes/mod.rs` at line 1561.

# Does not own

This file does not own another crate’s authority, runtime effects from module import, or implementation of its child modules.

# Invariants

Export stable approved interfaces for `debit_note_reference.rs`, `debit_note_request.rs`, `financial_effect_reference.rs`, `original_document_reference.rs`, `overcharge_evidence.rs`, `quantity_adjustment_evidence.rs`, `reconciliation.rs`, `return_evidence.rs`, `supplier_acknowledgement.rs`. Module registration must neither create records nor choose defaults for missing authorities. Treat requested, planned, owner-accepted and evidenced actual outcomes as distinct. Every match and write stays within authorized tenant, Book and operator scope. Expose each previously verified child interface only in its declared role: `debit_note_reference.rs`, `debit_note_request.rs`, `financial_effect_reference.rs`, `original_document_reference.rs`, `overcharge_evidence.rs`, `quantity_adjustment_evidence.rs`, `reconciliation.rs`, `return_evidence.rs`, `supplier_acknowledgement.rs`. Importing the group dispatches no work.

# Integration

~~~text
authorized correction, original invoice and owner approval
   ↓
Src Debit Notes module boundary
   ↓
Payables and adjustment reconciliation
~~~

# Scalability

No semantic limit is imposed on valid Purchases records. Page or stream at a pinned snapshot within caller policy budgets; incomplete results carry continuation or explicit coverage.

# Determinism

Pin input revisions and effective instants; order by original document and adjustment operation ID. Do not use runtime wall-clock order as a business revision. Preserve historical editions after correction.

# Resource safety

Use safe Rust and checked arithmetic. Bound temporary buffers and locks; never hold a write lock through external work. Cancel at durable boundaries, and reconcile already-dispatched requests by original scoped ID.

# Errors

Distinguish InvalidInput, ScopeDenied, StaleRevision, Conflict, Unsupported and OutcomeUnknown. Surface qualified rejections separately from absent evidence or disconnected providers; report no confirmed effect until its owner receipt is known.

# Serialization

Use versioned serialization for note, original line, exact amount/currency and financial outcome kind. Carry exact quantities and explicit units, UTC instants with origin timezone where relevant, and stable IDs without lossy normalization. Preserve unknown separately from zero and absent.

# Testing

**Proposed; NotRun.** Return and credit are independent. Authorize return of two of nine accepted units, supplier receives one, independently issues credit for one, and no refund receipt exists. Keep each scope distinct; if the same return is replayed do not consume eligibility twice. Cancellation can cover only explicitly eligible outstanding units. In a synthetic composition fixture, import each previously qualified child (`debit_note_reference.rs`, `debit_note_request.rs`, `financial_effect_reference.rs`, `original_document_reference.rs`, `overcharge_evidence.rs`, `quantity_adjustment_evidence.rs`, `reconciliation.rs`, `return_evidence.rs`, `supplier_acknowledgement.rs`) from the owner module and compare its typed scope with the declared evidence. A child missing or from an incompatible scope must not silently reappear via a sibling export. Observe no service calls or owner writes when importing this module.

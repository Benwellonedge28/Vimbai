<!-- Src Receipts module boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns composition of the named receipts module interfaces, including `duplicate_receipt.rs`, `excess_receipt.rs`, `goods_receipt_reference.rs`, `missing_receipt.rs`, `partial_receipt.rs`, `receipt.rs`, `receipt_correction.rs`, `receipt_date.rs`, `receipt_line.rs`, `receipt_reference.rs`, `receipt_source.rs`, `receipt_type.rs`, `service_receipt_reference.rs`, `validation.rs`. The pinned owner design declares `src/receipts/mod.rs` at line 1068.

# Does not own

This file does not own another crate’s authority, runtime effects from module import, or implementation of its child modules.

# Invariants

Export stable approved interfaces for `duplicate_receipt.rs`, `excess_receipt.rs`, `goods_receipt_reference.rs`, `missing_receipt.rs`, `partial_receipt.rs`, `receipt.rs`, `receipt_correction.rs`, `receipt_date.rs`, `receipt_line.rs`, `receipt_reference.rs`, `receipt_source.rs`, `receipt_type.rs`, `service_receipt_reference.rs`, `validation.rs`. Module registration must neither create records nor choose defaults for missing authorities. Treat requested, planned, owner-accepted and evidenced actual outcomes as distinct. Every match and write stays within authorized tenant, Book and operator scope. Expose each previously verified child interface only in its declared role: `duplicate_receipt.rs`, `excess_receipt.rs`, `goods_receipt_reference.rs`, `missing_receipt.rs`, `partial_receipt.rs`, `receipt.rs`, `receipt_correction.rs`, `receipt_date.rs`, `receipt_line.rs`, `receipt_reference.rs`, `receipt_source.rs`, `receipt_type.rs`, `service_receipt_reference.rs`, `validation.rs`. Importing the group dispatches no work.

# Integration

~~~text
qualified receipt, warehouse, service or work source
   ↓
Src Receipts module boundary
   ↓
matching and purchase acceptance
~~~

# Scalability

No semantic limit is imposed on valid Purchases records. Page or stream at a pinned snapshot within caller policy budgets; incomplete results carry continuation or explicit coverage.

# Determinism

Pin input revisions and effective instants; order by source scope, receipt identity and evidence version. Do not use runtime wall-clock order as a business revision. Preserve historical editions after correction.

# Resource safety

Use safe Rust and checked arithmetic. Bound temporary buffers and locks; never hold a write lock through external work. Cancel at durable boundaries, and reconcile already-dispatched requests by original scoped ID.

# Errors

Distinguish InvalidInput, ScopeDenied, StaleRevision, Conflict, Unsupported and OutcomeUnknown. Surface qualified rejections separately from absent evidence or disconnected providers; report no confirmed effect until its owner receipt is known.

# Serialization

Use versioned serialization for line, lot/serial, exact units, independent owner proof and chronology. Carry exact quantities and explicit units, UTC instants with origin timezone where relevant, and stable IDs without lossy normalization. Preserve unknown separately from zero and absent.

# Testing

**Proposed; NotRun.** Partial receipt and independent quality. Order 12 units, supplier dispatches 10 and warehouse records 10; inspection accepts 9 and holds 1. Show 9 accepted and 3 remaining authorized acceptance with 1 of them received but held. Supplier dispatch and warehouse quantity do not grant payable status. Replay does not increase counts. In a synthetic composition fixture, import each previously qualified child (`duplicate_receipt.rs`, `excess_receipt.rs`, `goods_receipt_reference.rs`, `missing_receipt.rs`, `partial_receipt.rs`, `receipt.rs`, `receipt_correction.rs`, `receipt_date.rs`, `receipt_line.rs`, `receipt_reference.rs`, `receipt_source.rs`, `receipt_type.rs`, `service_receipt_reference.rs`, `validation.rs`) from the owner module and compare its typed scope with the declared evidence. A child missing or from an incompatible scope must not silently reappear via a sibling export. Observe no service calls or owner writes when importing this module.

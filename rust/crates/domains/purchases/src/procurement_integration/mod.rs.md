<!-- Src Procurement Integration interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `acquisition_progress.rs`, `amendment_reference.rs`, `approved_terms_evidence.rs`, `commitment_consumption_request.rs`, `commitment_release_request.rs`, `order_line_reference.rs`, `purchase_order_reference.rs`, `reconciliation.rs`, `requisition_reference.rs`, `supplier_fulfilment_evidence.rs`. The pinned owner design declares `src/procurement_integration/mod.rs` at line 1708.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Export stable approved interfaces for `acquisition_progress.rs`, `amendment_reference.rs`, `approved_terms_evidence.rs`, `commitment_consumption_request.rs`, `commitment_release_request.rs`, `order_line_reference.rs`, `purchase_order_reference.rs`, `reconciliation.rs`, `requisition_reference.rs`, `supplier_fulfilment_evidence.rs`. Module registration must neither create records nor choose defaults for missing authorities. Treat requested, planned, owner-accepted and evidenced actual outcomes as distinct. Every match and write stays within authorized tenant, Book and operator scope. Verify the declared composition of these previously qualified child contracts: `acquisition_progress.rs`, `amendment_reference.rs`, `approved_terms_evidence.rs`, `commitment_consumption_request.rs`, `commitment_release_request.rs`, `order_line_reference.rs`, `purchase_order_reference.rs`, `reconciliation.rs`, `requisition_reference.rs`, `supplier_fulfilment_evidence.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
authorized commitment and acquisition authorities
   ↓
Src Procurement Integration interface composition
   ↓
Procurement owner ports and Purchases reader
~~~

# Scalability

No semantic limit is imposed on valid Purchases records. Page or stream at a pinned snapshot within caller policy budgets; incomplete results carry continuation or explicit coverage.

# Determinism

Pin input revisions and effective instants; order by original operation and accepted owner revision. Do not use runtime wall-clock order as a business revision. Preserve historical editions after correction.

# Resource safety

Use safe Rust and checked arithmetic. Bound temporary buffers and locks; never hold a write lock through external work. Cancel at durable boundaries, and reconcile already-dispatched requests by original scoped ID.

# Errors

Distinguish InvalidInput, ScopeDenied, StaleRevision, Conflict, Unsupported and OutcomeUnknown. Surface qualified rejections separately from absent evidence or disconnected providers; report no confirmed effect until its owner receipt is known.

# Serialization

Use versioned serialization for PO/line, received/accepted unit, qualified scope/commitment receipt. Carry exact quantities and explicit units, UTC instants with origin timezone where relevant, and stable IDs without lossy normalization. Preserve unknown separately from zero and absent.

# Testing

**Proposed; NotRun.** Agreement headroom and lost reply. Procurement approved release for four units and only two remain after previous qualified acquisition. Two simultaneous attempts contend for final two. Only one consumes the qualified remainder; resolve lost reply by original operation, never reuse headroom until outcome known. For this module, compare closure over `acquisition_progress.rs`, `amendment_reference.rs`, `approved_terms_evidence.rs`, `commitment_consumption_request.rs`, `commitment_release_request.rs`, `order_line_reference.rs`, `purchase_order_reference.rs`, `reconciliation.rs`, `requisition_reference.rs`, `supplier_fulfilment_evidence.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.

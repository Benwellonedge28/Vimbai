<!-- Src Returns interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `completion.rs`, `inventory_return_reference.rs`, `logistics_reference.rs`, `original_purchase_reference.rs`, `purchase_return.rs`, `quantity_eligibility.rs`, `reconciliation.rs`, `refund_reference.rs`, `replacement_reference.rs`, `return_authorisation.rs`, `return_condition.rs`, `return_line.rs`, `return_reason.rs`, `supplier_acceptance.rs`, `supplier_credit_reference.rs`. The pinned owner design declares `src/returns/mod.rs` at line 1535.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Export stable approved interfaces for `completion.rs`, `inventory_return_reference.rs`, `logistics_reference.rs`, `original_purchase_reference.rs`, `purchase_return.rs`, `quantity_eligibility.rs`, `reconciliation.rs`, `refund_reference.rs`, `replacement_reference.rs`, `return_authorisation.rs`, `return_condition.rs`, `return_line.rs`, `return_reason.rs`, `supplier_acceptance.rs`, `supplier_credit_reference.rs`. Module registration must neither create records nor choose defaults for missing authorities. Treat requested, planned, owner-accepted and evidenced actual outcomes as distinct. Every match and write stays within authorized tenant, Book and operator scope. Verify the declared composition of these previously qualified child contracts: `completion.rs`, `inventory_return_reference.rs`, `logistics_reference.rs`, `original_purchase_reference.rs`, `purchase_return.rs`, `quantity_eligibility.rs`, `reconciliation.rs`, `refund_reference.rs`, `replacement_reference.rs`, `return_authorisation.rs`, `return_condition.rs`, `return_line.rs`, `return_reason.rs`, `supplier_acceptance.rs`, `supplier_credit_reference.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
independently accepted acquisition and return owners
   ↓
Src Returns interface composition
   ↓
returns, credit and qualified reconciliation
~~~

# Scalability

No semantic limit is imposed on valid Purchases records. Page or stream at a pinned snapshot within caller policy budgets; incomplete results carry continuation or explicit coverage.

# Determinism

Pin input revisions and effective instants; order by receipt scope and original return operation. Do not use runtime wall-clock order as a business revision. Preserve historical editions after correction.

# Resource safety

Use safe Rust and checked arithmetic. Bound temporary buffers and locks; never hold a write lock through external work. Cancel at durable boundaries, and reconcile already-dispatched requests by original scoped ID.

# Errors

Distinguish InvalidInput, ScopeDenied, StaleRevision, Conflict, Unsupported and OutcomeUnknown. Surface qualified rejections separately from absent evidence or disconnected providers; report no confirmed effect until its owner receipt is known.

# Serialization

Use versioned serialization for original line, returned units, condition and independent disposition. Carry exact quantities and explicit units, UTC instants with origin timezone where relevant, and stable IDs without lossy normalization. Preserve unknown separately from zero and absent.

# Testing

**Proposed; NotRun.** Return and credit are independent. Authorize return of two of nine accepted units, supplier receives one, independently issues credit for one, and no refund receipt exists. Keep each scope distinct; if the same return is replayed do not consume eligibility twice. Cancellation can cover only explicitly eligible outstanding units. For this module, compare closure over `completion.rs`, `inventory_return_reference.rs`, `logistics_reference.rs`, `original_purchase_reference.rs`, `purchase_return.rs`, `quantity_eligibility.rs`, `reconciliation.rs`, `refund_reference.rs`, `replacement_reference.rs`, `return_authorisation.rs`, `return_condition.rs`, `return_line.rs`, `return_reason.rs`, `supplier_acceptance.rs`, `supplier_credit_reference.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.

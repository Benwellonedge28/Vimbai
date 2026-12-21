<!-- Reconciliation; planned design only, no implementation claimed. -->

# Ownership

This file owns the reconciliation module public surface, including commission_reconciliation.rs, delivery_to_acceptance.rs, discrepancy.rs, fulfilment_to_delivery.rs, fulfilment_to_invoice.rs, invoice_to_receivable.rs, order_to_fulfilment.rs, order_to_reservation.rs. The pinned owner design declares `src/reconciliation/mod.rs` at line 2238.

# Does not own

This file does not own Book or tenancy membership, legal qualification, funds custody, accounting recognition, ledger posting, or the mutable records maintained by an external owner.

# Invariants

Export stable approved interfaces for `commission_reconciliation.rs`, `delivery_to_acceptance.rs`, `discrepancy.rs`, `fulfilment_to_delivery.rs`, `fulfilment_to_invoice.rs`, `invoice_to_receivable.rs`, `order_to_fulfilment.rs`, `order_to_reservation.rs`, `quotation_to_order.rs`, `reconciliation_case.rs`, `reconciliation_request.rs`, `reconciliation_result.rs`, `remediation_request.rs`, `return_to_adjustment.rs`, `return_to_inventory.rs`, `sale_to_recognition.rs`, `sale_to_settlement.rs`. Module registration must neither create records nor choose defaults for missing authorities. Treat requested, planned, owner-accepted and evidenced actual outcomes as distinct. Every match and write stays within authorized tenant, Book and operator scope.

# Integration

~~~text
qualified Sales, stock, invoices, payment and posting evidence
   ↓
Reconciliation
   ↓
approved discrepancy reviewers
~~~

# Scalability

No semantic limit is imposed on valid Sales records. Page or stream at a pinned snapshot within caller policy budgets; incomplete results carry continuation or explicit coverage.

# Determinism

Pin input revisions and effective instants; order by period, line and authority receipt IDs. Do not use runtime wall-clock order as a business revision. Preserve historical editions after correction.

# Resource safety

Use safe Rust and checked arithmetic. Bound temporary buffers and locks; never hold a write lock through external work. Cancel at durable boundaries, and reconcile already-dispatched requests by original scoped ID.

# Errors

Distinguish InvalidInput, ScopeDenied, StaleRevision, Conflict, Unsupported and OutcomeUnknown. Surface qualified rejections separately from absent evidence or disconnected providers; report no confirmed effect until its owner receipt is known.

# Serialization

Use versioned serialization for original IDs, amounts/units, coverage and outcome kind. Carry exact quantities and explicit units, UTC instants with origin timezone where relevant, and stable IDs without lossy normalization. Preserve unknown separately from zero and absent.

# Testing

**Proposed; NotRun.** Independent recognition and settlement. Given ten ordered units, six accepted, an issued invoice for six and a local paid marker with no independently qualified settlement or posting receipt, display those independently. Do not recreate invoice on lost reply; use the original ID. An equal amount from unrelated Book cannot qualify. For reconciliation, run the following synthetic assertion without contacting real owners or providers: Run an isolated use-site check importing the documented surface for commission_reconciliation.rs, delivery_to_acceptance.rs, discrepancy.rs, fulfilment_to_delivery.rs, fulfilment_to_invoice.rs, invoice_to_receivable.rs, order_to_fulfilment.rs, order_to_reservation.rs. The module import alone must leave owner records and effect counts unchanged. Run the explicit archived-case call through its typed boundary and verify no silent substitution of missing owner evidence.

# Ownership

This file owns mod for Purchases `supplier_invoices`. Planned Rust target: `src/supplier_invoices/mod.rs`. This is a design contract, not an existing callable interface.

Exact repository placement verified against pinned master line 1091; planned design only, not implementation evidence.

# Does not own

This file does not own Book or tenancy membership, legal qualification, funds custody, accounting recognition, ledger posting, or the mutable records maintained by an external owner.

# Invariants

Expose staged received bill, owner-qualified invoice identity, match outcome and separate approval/receipt reads without creating liabilities or ledger writes. Treat requested, planned, owner-accepted and evidenced actual outcomes as distinct. Every match and write stays within authorized tenant, Book and operator scope.

Reconciliation rule: Expose only the pinned direct administrative child contracts supplier_invoice_reference.rs, received_invoice.rs, invoice_identity.rs, invoice_line_evidence.rs, invoice_date.rs, due_date_evidence.rs, currency_evidence.rs, amount_evidence.rs, tax_evidence.rs, invoice_revision.rs, duplicate_detection.rs, validation_status.rs, matching_status.rs, approval_status.rs, reconciliation.rs; imported module registration is inert, not execution or owner receipt.

# Integration

```text
approved supplier document and accepted match evidence
   ↓
mod
   ↓
Payables and purchase qualification
```

# Scalability

No semantic limit is imposed on valid Purchases records. Page or stream at a pinned snapshot within caller policy budgets; incomplete results carry continuation or explicit coverage.

# Determinism

Pin input revisions and effective instants; order by invoice/line and owner effect sequence. Do not use runtime wall-clock order as a business revision. Preserve historical editions after correction.

# Resource safety

Use safe Rust and checked arithmetic. Bound temporary buffers and locks; never hold a write lock through external work. Cancel at durable boundaries, and reconcile already-dispatched requests by original scoped ID.

# Errors

Distinguish InvalidInput, ScopeDenied, StaleRevision, Conflict, Unsupported and OutcomeUnknown. Surface qualified rejections separately from absent evidence or disconnected providers; report no confirmed effect until its owner receipt is known.

# Serialization

Use versioned serialization for invoice identity, types, exact currency, scope and independent outcomes. Carry exact quantities and explicit units, UTC instants with origin timezone where relevant, and stable IDs without lossy normalization. Preserve unknown separately from zero and absent.

# Testing

File-specific proposed acceptance (NotRun): For purchases supplier_invoices load exactly 15 registered child descriptors from the approved catalogue; withhold reconciliation.rs and observe incomplete closure, no owner write or confirmed operation.

See [P130-G](../../PURCHASES-ACQUISITION-AND-MATCHING-ACCEPTANCE-130.md#p130-g) (NotRun). Build the acceptance fixture at this module boundary and isolate its invariant with one positive and one violating assertion. A rejected attempt must leave state and owner receipts unchanged.

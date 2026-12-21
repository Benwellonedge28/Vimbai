# Ownership

This file owns mod for Purchases `credit_notes`. Planned Rust target: `src/credit_notes/mod.rs`. This is a design contract, not an existing callable interface.

Exact repository placement verified against pinned master line 1577; planned design only, not implementation evidence.

# Does not own

This file does not own Book or tenancy membership, legal qualification, funds custody, accounting recognition, ledger posting, or the mutable records maintained by an external owner.

# Invariants

Expose accepted supplier credit evidence and original-invoice association, preserving adjustment and actual settlement as separate statuses. Treat requested, planned, owner-accepted and evidenced actual outcomes as distinct. Every match and write stays within authorized tenant, Book and operator scope.

Reconciliation rule: Expose only the pinned direct administrative child contracts received_credit_note.rs, credit_note_reference.rs, original_invoice_reference.rs, credit_reason.rs, amount_evidence.rs, tax_adjustment_evidence.rs, duplicate_detection.rs, matching.rs, financial_effect_reference.rs, reconciliation.rs; imported module registration is inert, not execution or owner receipt.

# Integration

```text
authorized supplier credit and original invoice refs
   ↓
mod
   ↓
Payables and reconciliation
```

# Scalability

No semantic limit is imposed on valid Purchases records. Page or stream at a pinned snapshot within caller policy budgets; incomplete results carry continuation or explicit coverage.

# Determinism

Pin input revisions and effective instants; order by original invoice and authorized credit revision. Do not use runtime wall-clock order as a business revision. Preserve historical editions after correction.

# Resource safety

Use safe Rust and checked arithmetic. Bound temporary buffers and locks; never hold a write lock through external work. Cancel at durable boundaries, and reconcile already-dispatched requests by original scoped ID.

# Errors

Distinguish InvalidInput, ScopeDenied, StaleRevision, Conflict, Unsupported and OutcomeUnknown. Surface qualified rejections separately from absent evidence or disconnected providers; report no confirmed effect until its owner receipt is known.

# Serialization

Use versioned serialization for note and invoice, exact scope/amount and receipt kind. Carry exact quantities and explicit units, UTC instants with origin timezone where relevant, and stable IDs without lossy normalization. Preserve unknown separately from zero and absent.

# Testing

File-specific proposed acceptance (NotRun): For purchases credit_notes load exactly 10 registered child descriptors from the approved catalogue; withhold reconciliation.rs and observe incomplete closure, no owner write or confirmed operation.

See [P130-D](../../PURCHASES-ACQUISITION-AND-MATCHING-ACCEPTANCE-130.md#p130-d) (NotRun). Build the acceptance fixture at this module boundary and isolate its invariant with one positive and one violating assertion. A rejected attempt must leave state and owner receipts unchanged.

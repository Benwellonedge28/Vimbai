# Ownership

This file owns mod for Sales `quotations`. Planned Rust target: `src/quotations/mod.rs`. This is a design contract, not an existing callable interface.

Exact repository placement verified against pinned master line 913; planned design only, not implementation evidence.

# Does not own

This file does not own Book or tenancy membership, legal qualification, funds custody, accounting recognition, ledger posting, or the mutable records maintained by an external owner.

# Invariants

Expose draft, validation, authorized issue, immutable edition and qualified acceptance ports; no conversion on module registration. Treat requested, planned, owner-accepted and evidenced actual outcomes as distinct. Every match and write stays within authorized tenant, Book and operator scope.

Reconciliation rule: Expose only the pinned direct administrative child contracts quotation.rs, quotation_line.rs, quotation_revision.rs, creation.rs, amendment.rs, price_snapshot.rs, quantity_snapshot.rs, tax_reference.rs, discount_reference.rs, delivery_terms.rs, validity_period.rs, submission.rs, customer_response.rs, acceptance.rs, rejection.rs, expiry.rs, conversion.rs, validation.rs; imported module registration is inert, not execution or owner receipt.

# Integration

```text
approved Sales draft and authority owners
   ↓
mod
   ↓
external quote readers and internal conversion
```

# Scalability

No semantic limit is imposed on valid Sales records. Page or stream at a pinned snapshot within caller policy budgets; incomplete results carry continuation or explicit coverage.

# Determinism

Pin input revisions and effective instants; order by quote ID and issuance revision. Do not use runtime wall-clock order as a business revision. Preserve historical editions after correction.

# Resource safety

Use safe Rust and checked arithmetic. Bound temporary buffers and locks; never hold a write lock through external work. Cancel at durable boundaries, and reconcile already-dispatched requests by original scoped ID.

# Errors

Distinguish InvalidInput, ScopeDenied, StaleRevision, Conflict, Unsupported and OutcomeUnknown. Surface qualified rejections separately from absent evidence or disconnected providers; report no confirmed effect until its owner receipt is known.

# Serialization

Use versioned serialization for quote edition, party scope, expiry and qualified receipt. Carry exact quantities and explicit units, UTC instants with origin timezone where relevant, and stable IDs without lossy normalization. Preserve unknown separately from zero and absent.

# Testing

File-specific proposed acceptance (NotRun): For sales quotations load exactly 18 registered child descriptors from the approved catalogue; withhold validation.rs and observe incomplete closure, no owner write or confirmed operation.

See [S127-B](../../SALES-ORDER-AND-FULFILMENT-ACCEPTANCE-127.md#s127-b) (NotRun). Build the acceptance fixture at this module boundary and isolate its invariant with one positive and one violating assertion. A rejected attempt must leave state and owner receipts unchanged.

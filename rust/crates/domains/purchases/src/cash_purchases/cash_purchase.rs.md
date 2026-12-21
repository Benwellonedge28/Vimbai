# Ownership

This file owns cash purchase for Purchases `cash_purchases`. Planned Rust target: `src/cash_purchases/cash_purchase.rs`. This is a design contract, not an existing callable interface.


Exact planned placement: [pinned master](../../PURCHASES-DESIGN.md) at source line 724; this is a design contract, not a source implementation or execution assertion.

# Does not own

This file does not own Book or tenancy membership, legal qualification, funds custody, accounting recognition, ledger posting, or the mutable records maintained by an external owner.

# Invariants

Own immediate purchase evidence independently of custody and posting. Treat requested, planned, owner-accepted and evidenced actual outcomes as distinct. Every match and write stays within authorized tenant, Book and operator scope.

Reconciliation rule: Cash purchase record carries a supplier purchase receipt and independently observed tender reference as separate fields; recorded cash exchange cannot imply received stock or ledger posting.

# Integration

```text
authorized cash and independent commercial records
   ↓
cash purchase
   ↓
purchase and cash reconciliation
```

# Scalability

No semantic limit is imposed on valid Purchases records. Page or stream at a pinned snapshot within caller policy budgets; incomplete results carry continuation or explicit coverage.

# Determinism

Pin input revisions and effective instants; order by purchase and external settlement ID. Do not use runtime wall-clock order as a business revision. Preserve historical editions after correction.

# Resource safety

Use safe Rust and checked arithmetic. Bound temporary buffers and locks; never hold a write lock through external work. Cancel at durable boundaries, and reconcile already-dispatched requests by original scoped ID.

# Errors

Distinguish InvalidInput, ScopeDenied, StaleRevision, Conflict, Unsupported and OutcomeUnknown. Surface qualified rejections separately from absent evidence or disconnected providers; report no confirmed effect until its owner receipt is known.

# Serialization

Use versioned serialization for purchase ID, exact tender/change currency and proof kind. Carry exact quantities and explicit units, UTC instants with origin timezone where relevant, and stable IDs without lossy normalization. Preserve unknown separately from zero and absent.

# Testing

File-specific acceptance (NotRun): Read a USD12 stationery purchase receipt R1 with no independently observed settlement or inventory receipt; show purchase amount USD12, settlement unknown, stock receipt absent and posting unknown.

See [P131-B](../../PURCHASES-OWNER-HANDOFFS-ACCEPTANCE-131.md#p131-b) (NotRun). Build the acceptance fixture at this module boundary and isolate its invariant with one positive and one violating assertion. A rejected attempt must leave state and owner receipts unchanged.

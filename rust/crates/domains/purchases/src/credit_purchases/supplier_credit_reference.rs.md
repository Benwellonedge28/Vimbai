<!-- Supplier credit reference; planned design only, no implementation claimed. -->

# Ownership

This file owns supplier credit reference for Purchases `credit_purchases`. The pinned owner design declares `src/credit_purchases/supplier_credit_reference.rs` at line 743.

# Does not own

This file does not own Book or tenancy membership, legal qualification, funds custody, accounting recognition, ledger posting, or the mutable records maintained by an external owner.

# Invariants

Read qualified credit note and allocation effect, not refunds transferred. Treat requested, planned, owner-accepted and evidenced actual outcomes as distinct. Every match and write stays within authorized tenant, Book and operator scope.

# Integration

~~~text
authorized supplier credit and Accounting/Payables
   ↓
Supplier credit reference
   ↓
purchase and credit evidence readers
~~~

# Scalability

No semantic limit is imposed on valid Purchases records. Page or stream at a pinned snapshot within caller policy budgets; incomplete results carry continuation or explicit coverage.

# Determinism

Pin input revisions and effective instants; order by liability and receipt edition. Do not use runtime wall-clock order as a business revision. Preserve historical editions after correction.

# Resource safety

Use safe Rust and checked arithmetic. Bound temporary buffers and locks; never hold a write lock through external work. Cancel at durable boundaries, and reconcile already-dispatched requests by original scoped ID.

# Errors

Distinguish InvalidInput, ScopeDenied, StaleRevision, Conflict, Unsupported and OutcomeUnknown. Surface qualified rejections separately from absent evidence or disconnected providers; report no confirmed effect until its owner receipt is known.

# Serialization

Use versioned serialization for credit terms, liability, currency and independent states. Carry exact quantities and explicit units, UTC instants with origin timezone where relevant, and stable IDs without lossy normalization. Preserve unknown separately from zero and absent.

# Testing

**Proposed; NotRun.** Received bill versus liability and posting. Record vendor bill USD 100 and a qualified accepted receipt covering USD 75. Independent Accounting qualifies USD 75 as liability; no posting receipt exists and no funds settled. Show 100 billed, 75 qualified liability, 25 unresolved matching, posting unknown. A qualified posting receipt later matches exact original operation and scope, not simply amount. For supplier credit reference, run the following synthetic assertion without contacting real owners or providers: Record an estimate and independently evidenced actual for the same scoped object. Equal numeric values must not elevate the estimate or double-count the qualified result.

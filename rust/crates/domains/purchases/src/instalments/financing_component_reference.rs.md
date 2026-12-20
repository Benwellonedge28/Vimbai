<!-- Financing component reference; planned design only, no implementation claimed. -->

# Ownership

This file owns financing component reference for Purchases `instalments`. The pinned owner design declares `src/instalments/financing_component_reference.rs` at line 1522.

# Does not own

This file does not own Book or tenancy membership, legal qualification, funds custody, accounting recognition, ledger posting, or the mutable records maintained by an external owner.

# Invariants

Read competent owner calculation/method and exact currency; no financing advice or recognition. Treat requested, planned, owner-accepted and evidenced actual outcomes as distinct. Every match and write stays within authorized tenant, Book and operator scope.

# Integration

~~~text
qualified financing terms and receipt authorities
   ↓
Financing component reference
   ↓
purchases and settlement readers
~~~

# Scalability

No semantic limit is imposed on valid Purchases records. Page or stream at a pinned snapshot within caller policy budgets; incomplete results carry continuation or explicit coverage.

# Determinism

Pin input revisions and effective instants; order by schedule edition and occurrence ID. Do not use runtime wall-clock order as a business revision. Preserve historical editions after correction.

# Resource safety

Use safe Rust and checked arithmetic. Bound temporary buffers and locks; never hold a write lock through external work. Cancel at durable boundaries, and reconcile already-dispatched requests by original scoped ID.

# Errors

Distinguish InvalidInput, ScopeDenied, StaleRevision, Conflict, Unsupported and OutcomeUnknown. Surface qualified rejections separately from absent evidence or disconnected providers; report no confirmed effect until its owner receipt is known.

# Serialization

Use versioned serialization for installment occurrence, scope, exact currency and outcome. Carry exact quantities and explicit units, UTC instants with origin timezone where relevant, and stable IDs without lossy normalization. Preserve unknown separately from zero and absent.

# Testing

**Proposed; NotRun.** Advance and multiple settlement legs. For original USD 30 advance, Treasury independently evidences USD 30 transferred and Payables applies USD 20. Show USD 10 unapplied and never apply again after retry. A separately confirmed different-currency leg remains separate without qualified conversion; local observations cannot prove transfer. For financing component reference, run the following synthetic assertion without contacting real owners or providers: Record an estimate and independently evidenced actual for the same scoped object. Equal numeric values must not elevate the estimate or double-count the qualified result.

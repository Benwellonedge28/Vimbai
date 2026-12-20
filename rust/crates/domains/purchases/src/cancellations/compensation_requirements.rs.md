<!-- Compensation requirements; planned design only, no implementation claimed. -->

# Ownership

This file owns compensation requirements for Purchases `cancellations`. The pinned owner design declares `src/cancellations/compensation_requirements.rs` at line 1630.

# Does not own

This file does not own Book or tenancy membership, legal qualification, funds custody, accounting recognition, ledger posting, or the mutable records maintained by an external owner.

# Invariants

Identify explicit consumer-owner compensation evidence; never delete accepted history. Treat requested, planned, owner-accepted and evidenced actual outcomes as distinct. Every match and write stays within authorized tenant, Book and operator scope.

# Integration

~~~text
approved outstanding cancellation and independent release owner
   ↓
Compensation requirements
   ↓
purchase case and reconciliation readers
~~~

# Scalability

No semantic limit is imposed on valid Purchases records. Page or stream at a pinned snapshot within caller policy budgets; incomplete results carry continuation or explicit coverage.

# Determinism

Pin input revisions and effective instants; order by base revision and durable commit order. Do not use runtime wall-clock order as a business revision. Preserve historical editions after correction.

# Resource safety

Use safe Rust and checked arithmetic. Bound temporary buffers and locks; never hold a write lock through external work. Cancel at durable boundaries, and reconcile already-dispatched requests by original scoped ID.

# Errors

Distinguish InvalidInput, ScopeDenied, StaleRevision, Conflict, Unsupported and OutcomeUnknown. Surface qualified rejections separately from absent evidence or disconnected providers; report no confirmed effect until its owner receipt is known.

# Serialization

Use versioned serialization for original line, exact quantity, active scope and receipt state. Carry exact quantities and explicit units, UTC instants with origin timezone where relevant, and stable IDs without lossy normalization. Preserve unknown separately from zero and absent.

# Testing

**Proposed; NotRun.** Return and credit are independent. Authorize return of two of nine accepted units, supplier receives one, independently issues credit for one, and no refund receipt exists. Keep each scope distinct; if the same return is replayed do not consume eligibility twice. Cancellation can cover only explicitly eligible outstanding units. For compensation requirements, run the following synthetic assertion without contacting real owners or providers: Record an estimate and independently evidenced actual for the same scoped object. Equal numeric values must not elevate the estimate or double-count the qualified result.

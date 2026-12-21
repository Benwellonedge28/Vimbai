<!-- Sales cancellation eligibility contract; planned design only, no implementation claimed. -->

# Ownership

This file owns cancellation eligibility for Sales `cancellations`. Planned Rust target: `src/cancellations/cancellation_eligibility.rs`. This is a design contract, not an existing callable interface.

# Does not own

This file does not own Book or tenancy membership, legal qualification, funds custody, accounting recognition, ledger posting, or the mutable records maintained by an external owner; no live communications, procurement execution or stock/financial effects.

# Invariants

Separate outstanding cancellable portions from accepted, shipped and disputed quantities

# Integration

~~~text
validated requests and qualified disposition
   ↓
Sales cancellation eligibility contract
   ↓
Sales and fulfilment readers
~~~

# Scalability

No semantic limit is imposed on valid Sales records. Page or stream at a pinned snapshot within caller policy budgets; incomplete results carry continuation or explicit coverage

# Determinism

Pin input revisions and effective instants; order by line ID, original operation and owner revision. Do not use runtime wall-clock order as a business revision. Preserve historical editions after correction

# Resource safety

Use safe Rust and checked arithmetic. Bound temporary buffers and locks; never hold a write lock through external work. Cancel at durable boundaries, and reconcile already-dispatched requests by original scoped ID

# Errors

Distinguish InvalidInput, ScopeDenied, StaleRevision, Conflict, Unsupported and OutcomeUnknown. Surface qualified rejections separately from absent evidence or disconnected providers; report no confirmed effect until its owner receipt is known

# Serialization

Use versioned serialization for object and line, exact quantity, reason, status and receipts. Carry exact quantities and explicit units, UTC instants with origin timezone where relevant, and stable IDs without lossy normalization. Preserve unknown separately from zero and absent

# Testing

**Proposed; NotRun.** Scenario anchor—not runtime evidence: Partial cancellation. Cancel three outstanding units of an order with six already accepted and four outstanding. Preserve six accepted and one open after valid cancellation; stock release is a separate receipt and no refund is inferred. Check the cancellation eligibility boundary against the named owner proof.

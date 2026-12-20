<!-- Sales interrupted recognition contract; planned design only, no implementation claimed. -->

# Ownership

This file owns interrupted recognition for Sales `resilience`. Planned Rust target: `src/resilience/interrupted_recognition.rs`. This is a design contract, not an existing callable interface.

# Does not own

This file does not own Book or tenancy membership, legal qualification, funds custody, accounting recognition, ledger posting, or the mutable records maintained by an external owner; no live communications, procurement execution, transfer of funds, physical controls or stock/financial effects.

# Invariants

Reconcile Accounting and separately posted ledger evidence; no additional journal merely on timeout

# Integration

~~~text
qualified health, scoped command and interrupted evidence
   ↓
Sales interrupted recognition contract
   ↓
Sales adapters and repair/read paths
~~~

# Scalability

No semantic limit is imposed on valid Sales records. Page or stream at a pinned snapshot within caller policy budgets; incomplete results carry continuation or explicit coverage

# Determinism

Pin input revisions and effective instants; order by original request and qualified outcome revision. Do not use runtime wall-clock order as a business revision. Preserve historical editions after correction

# Resource safety

Use safe Rust and checked arithmetic. Bound temporary buffers and locks; never hold a write lock through external work. Cancel at durable boundaries, and reconcile already-dispatched requests by original scoped ID

# Errors

Distinguish InvalidInput, ScopeDenied, StaleRevision, Conflict, Unsupported and OutcomeUnknown. Surface qualified rejections separately from absent evidence or disconnected providers; report no confirmed effect until its owner receipt is known

# Serialization

Use versioned serialization for stage, original operation, failure class and safe next action. Carry exact quantities and explicit units, UTC instants with origin timezone where relevant, and stable IDs without lossy normalization. Preserve unknown separately from zero and absent

# Testing

**Proposed; NotRun.** Rev176 named scenario (NotRun): Interrupted checkout across owners. Inject crash after Inventory reservation and before qualified invoice result. Recovery uses one original operation with separate owner outcomes; no new stock movement, invoice, payment or journal is fabricated. A reversal needs independent owner approval/evidence. Exercise the archived interrupted recognition invariant under that exact scoped evidence; check unknown and wrong-scope proof independently and record no dependent effect

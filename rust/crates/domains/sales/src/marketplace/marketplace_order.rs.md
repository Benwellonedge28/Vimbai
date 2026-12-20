<!-- Sales marketplace order contract; planned design only, no implementation claimed. -->

# Ownership

This file owns marketplace order for Sales `marketplace`. Planned Rust target: `src/marketplace/marketplace_order.rs`. This is a design contract, not an existing callable interface.

# Does not own

This file does not own Book or tenancy membership, legal qualification, funds custody, accounting recognition, ledger posting, or the mutable records maintained by an external owner; no live communications, procurement execution, transfer of funds, physical controls or stock/financial effects.

# Invariants

Normalize one external order to stable local root; keep source paid state distinct from independently evidenced settlement

# Integration

~~~text
authorized marketplace app and separate seller Books
   ↓
Sales marketplace order contract
   ↓
Sales intake and settlement evidence readers
~~~

# Scalability

No semantic limit is imposed on valid Sales records. Page or stream at a pinned snapshot within caller policy budgets; incomplete results carry continuation or explicit coverage

# Determinism

Pin input revisions and effective instants; order by source, seller scope and immutable line identity. Do not use runtime wall-clock order as a business revision. Preserve historical editions after correction

# Resource safety

Use safe Rust and checked arithmetic. Bound temporary buffers and locks; never hold a write lock through external work. Cancel at durable boundaries, and reconcile already-dispatched requests by original scoped ID

# Errors

Distinguish InvalidInput, ScopeDenied, StaleRevision, Conflict, Unsupported and OutcomeUnknown. Surface qualified rejections separately from absent evidence or disconnected providers; report no confirmed effect until its owner receipt is known

# Serialization

Use versioned serialization for marketplace/source ID, seller/Book scope, line quantities and qualified receipts. Carry exact quantities and explicit units, UTC instants with origin timezone where relevant, and stable IDs without lossy normalization. Preserve unknown separately from zero and absent

# Testing

**Proposed; NotRun.** Rev176 named scenario (NotRun): Multi-seller order and split delivery. Map ten ordered units to seller A six and B four; A accepts five and B accepts two. Keep seven accepted and three outstanding, sharing no cross-seller customer data; any settled amount requires seller-specific evidence. Wholesale split semantics must not collapse residual units. Exercise the archived marketplace order invariant under that exact scoped evidence; check unknown and wrong-scope proof independently and record no dependent effect

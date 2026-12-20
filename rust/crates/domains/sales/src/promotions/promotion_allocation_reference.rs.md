<!-- Sales promotion allocation reference contract; planned design only, no implementation claimed. -->

# Ownership

This file owns promotion allocation reference for Sales `promotions`. Planned Rust target: `src/promotions/promotion_allocation_reference.rs`. This is a design contract, not an existing callable interface.

# Does not own

This file does not own Book or tenancy membership, legal qualification, funds custody, accounting recognition, ledger posting, or the mutable records maintained by an external owner; no live communications, procurement execution, transfer of funds, physical controls or stock/financial effects.

# Invariants

Require exact allocation total to reconcile to accepted discount in same currency

# Integration

~~~text
approved promotion policy and owner consumption receipts
   ↓
Sales promotion allocation reference contract
   ↓
Sales pricing/discount projection
~~~

# Scalability

No semantic limit is imposed on valid Sales records. Page or stream at a pinned snapshot within caller policy budgets; incomplete results carry continuation or explicit coverage

# Determinism

Pin input revisions and effective instants; order by promotion, line and accepted receipt revision. Do not use runtime wall-clock order as a business revision. Preserve historical editions after correction

# Resource safety

Use safe Rust and checked arithmetic. Bound temporary buffers and locks; never hold a write lock through external work. Cancel at durable boundaries, and reconcile already-dispatched requests by original scoped ID

# Errors

Distinguish InvalidInput, ScopeDenied, StaleRevision, Conflict, Unsupported and OutcomeUnknown. Surface qualified rejections separately from absent evidence or disconnected providers; report no confirmed effect until its owner receipt is known

# Serialization

Use versioned serialization for rule ID/edition, eligible quantity, exact allocation and receipt. Carry exact quantities and explicit units, UTC instants with origin timezone where relevant, and stable IDs without lossy normalization. Preserve unknown separately from zero and absent

# Testing

**Proposed; NotRun.** Rev176 named scenario (NotRun): Exact prices and discounts. Accept explicit USD 0.03 bundle allocation at USD 0.01 and USD 0.02 under approved policy; replay preserves both. Mixed currency without owner conversion and absent tax basis do not silently default. Draft override without approval cannot change accepted amount. Exercise the archived promotion allocation reference invariant under that exact scoped evidence; check unknown and wrong-scope proof independently and record no dependent effect

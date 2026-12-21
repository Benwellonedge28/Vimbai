<!-- Sales reserve price reference contract; planned design only, no implementation claimed. -->

# Ownership

This file owns reserve price reference for Sales `auctions`. Planned Rust target: `src/auctions/reserve_price_reference.rs`. This is a design contract, not an existing callable interface.

# Does not own

This file does not own Book or tenancy membership, legal qualification, funds custody, accounting recognition, ledger posting, or the mutable records maintained by an external owner; no live communications, procurement execution, transfer of funds, physical controls or stock/financial effects.

# Invariants

Bind approved exact reserve and access scope; no disclosure outside authorized audience

# Integration

~~~text
approved commercial rules and authorized scoped bid intake
   ↓
Sales reserve price reference contract
   ↓
auction award and shared order conversion
~~~

# Scalability

No semantic limit is imposed on valid Sales records. Page or stream at a pinned snapshot within caller policy budgets; incomplete results carry continuation or explicit coverage

# Determinism

Pin input revisions and effective instants; order by lot and qualified bid order under pinned rules. Do not use runtime wall-clock order as a business revision. Preserve historical editions after correction

# Resource safety

Use safe Rust and checked arithmetic. Bound temporary buffers and locks; never hold a write lock through external work. Cancel at durable boundaries, and reconcile already-dispatched requests by original scoped ID

# Errors

Distinguish InvalidInput, ScopeDenied, StaleRevision, Conflict, Unsupported and OutcomeUnknown. Surface qualified rejections separately from absent evidence or disconnected providers; report no confirmed effect until its owner receipt is known

# Serialization

Use versioned serialization for auction/lot ID, exact bid amount/currency, immutable cutoff and award receipt. Carry exact quantities and explicit units, UTC instants with origin timezone where relevant, and stable IDs without lossy normalization. Preserve unknown separately from zero and absent

# Testing

**Proposed; NotRun.** Rev176 named scenario (NotRun): Auction close, award and sale. Two bid records arrive in reverse delivery order, one tied and one late at the closing instant. Apply pinned tie rules to eligible bids only; a reserve shortfall yields no award. Approved award may convert once to a Sales order. An award or local payment label never posts. Exercise the archived reserve price reference invariant under that exact scoped evidence; check unknown and wrong-scope proof independently and record no dependent effect

<!-- Purchases reciprocal transaction reference contract; planned design only, no implementation claimed. -->

# Ownership

This file owns reciprocal transaction reference for Purchases `intercompany`. Planned Rust target: `src/intercompany/reciprocal_transaction_reference.rs`. This is a design contract, not an existing callable interface.

# Does not own

This file does not own Book or tenancy membership, legal qualification, funds custody, accounting recognition, ledger posting, or the mutable records maintained by an external owner; no live communications, procurement execution, transfer of funds, physical controls or stock/financial effects.

# Invariants

Link verified separate entity/Book and immutable original references; no merge by name

# Integration

~~~text
independently qualified buyer and seller entity Books
   ↓
Purchases reciprocal transaction reference contract
   ↓
reciprocal review and consolidation inputs
~~~

# Scalability

No semantic limit is imposed on valid Purchases records. Page or stream at a pinned snapshot within caller policy budgets; incomplete results carry continuation or explicit coverage

# Determinism

Pin input revisions and effective instants; order by entity scope and independently qualified revision. Do not use runtime wall-clock order as a business revision. Preserve historical editions after correction

# Resource safety

Use safe Rust and checked arithmetic. Bound temporary buffers and locks; never hold a write lock through external work. Cancel at durable boundaries, and reconcile already-dispatched requests by original scoped ID

# Errors

Distinguish InvalidInput, ScopeDenied, StaleRevision, Conflict, Unsupported and OutcomeUnknown. Surface qualified rejections separately from absent evidence or disconnected providers; report no confirmed effect until its owner receipt is known

# Serialization

Use versioned serialization for scoped buyer/seller, paired references, quantities and amounts. Carry exact quantities and explicit units, UTC instants with origin timezone where relevant, and stable IDs without lossy normalization. Preserve unknown separately from zero and absent

# Testing

**Proposed; NotRun.** Rev176 named scenario (NotRun): Separate entities, currencies and consideration. Cross-Book counterpart record for same nominal amount in a different currency does not reconcile without verified identity and conversion. Barter has two distinct accepted legs; neither valuation nor one leg implies reciprocal fulfilment. Approved import documents are not settlement. Exercise the archived reciprocal transaction reference invariant under that exact scoped evidence; check unknown and wrong-scope proof independently and record no dependent effect

<!-- Purchases reciprocal obligation reference contract; planned design only, no implementation claimed. -->

# Ownership

This file owns reciprocal obligation reference for Purchases `non_monetary`. Planned Rust target: `src/non_monetary/reciprocal_obligation_reference.rs`. This is a design contract, not an existing callable interface.

# Does not own

This file does not own Book or tenancy membership, legal qualification, funds custody, accounting recognition, ledger posting, or the mutable records maintained by an external owner; no live communications, procurement execution, transfer of funds, physical controls or stock/financial effects.

# Invariants

Pin exact commitments from each competent owner with authority and effective terms

# Integration

~~~text
approved reciprocal obligations and valuation authority
   ↓
Purchases reciprocal obligation reference contract
   ↓
purchase consideration readers
~~~

# Scalability

No semantic limit is imposed on valid Purchases records. Page or stream at a pinned snapshot within caller policy budgets; incomplete results carry continuation or explicit coverage

# Determinism

Pin input revisions and effective instants; order by leg, receipt identity and accepted valuation revision. Do not use runtime wall-clock order as a business revision. Preserve historical editions after correction

# Resource safety

Use safe Rust and checked arithmetic. Bound temporary buffers and locks; never hold a write lock through external work. Cancel at durable boundaries, and reconcile already-dispatched requests by original scoped ID

# Errors

Distinguish InvalidInput, ScopeDenied, StaleRevision, Conflict, Unsupported and OutcomeUnknown. Surface qualified rejections separately from absent evidence or disconnected providers; report no confirmed effect until its owner receipt is known

# Serialization

Use versioned serialization for consideration leg, typed units, authority, valuation basis and outcome. Carry exact quantities and explicit units, UTC instants with origin timezone where relevant, and stable IDs without lossy normalization. Preserve unknown separately from zero and absent

# Testing

**Proposed; NotRun.** Rev176 named scenario (NotRun): Separate entities, currencies and consideration. Cross-Book counterpart record for same nominal amount in a different currency does not reconcile without verified identity and conversion. Barter has two distinct accepted legs; neither valuation nor one leg implies reciprocal fulfilment. Approved import documents are not settlement. Exercise the archived reciprocal obligation reference invariant under that exact scoped evidence; check unknown and wrong-scope proof independently and record no dependent effect

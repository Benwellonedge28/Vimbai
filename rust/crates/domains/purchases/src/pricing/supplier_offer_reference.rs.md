<!-- Purchases supplier offer reference contract; planned design only, no implementation claimed. -->

# Ownership

This file owns supplier offer reference for Purchases `pricing`. Planned Rust target: `src/pricing/supplier_offer_reference.rs`. This is a design contract, not an existing callable interface.

# Does not own

This file does not own Book or tenancy membership, legal qualification, funds custody, accounting recognition, ledger posting, or the mutable records maintained by an external owner; no live communications, procurement execution, transfer of funds, physical controls or stock/financial effects.

# Invariants

Map supplier quote identity, expiry, issuer and exact line scope, not finalized agreement

# Integration

~~~text
approved quote, contract and catalogue evidence
   ↓
Purchases supplier offer reference contract
   ↓
matching and Purchases snapshots
~~~

# Scalability

No semantic limit is imposed on valid Purchases records. Page or stream at a pinned snapshot within caller policy budgets; incomplete results carry continuation or explicit coverage

# Determinism

Pin input revisions and effective instants; order by line and accepted price revision. Do not use runtime wall-clock order as a business revision. Preserve historical editions after correction

# Resource safety

Use safe Rust and checked arithmetic. Bound temporary buffers and locks; never hold a write lock through external work. Cancel at durable boundaries, and reconcile already-dispatched requests by original scoped ID

# Errors

Distinguish InvalidInput, ScopeDenied, StaleRevision, Conflict, Unsupported and OutcomeUnknown. Surface qualified rejections separately from absent evidence or disconnected providers; report no confirmed effect until its owner receipt is known

# Serialization

Use versioned serialization for source edition, exact amount/currency, basis and quantities. Carry exact quantities and explicit units, UTC instants with origin timezone where relevant, and stable IDs without lossy normalization. Preserve unknown separately from zero and absent

# Testing

**Proposed; NotRun.** Rev176 named scenario (NotRun): Discrepant bill and exact price. With accepted 9 units at USD 2.50 and supplier invoice for USD 25.00, only USD 22.50 is supported. Report USD 2.50 variance; held unit cannot qualify without evidence. Equal invoice amount from wrong supplier/Book or incompatible unit still fails, even within numeric tolerance. Exercise the archived supplier offer reference invariant under that exact scoped evidence; check unknown and wrong-scope proof independently and record no dependent effect

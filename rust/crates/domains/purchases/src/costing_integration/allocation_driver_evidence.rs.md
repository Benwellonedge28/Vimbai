<!-- Purchases allocation driver evidence contract; planned design only, no implementation claimed. -->

# Ownership

This file owns allocation driver evidence for Purchases `costing_integration`. Planned Rust target: `src/costing_integration/allocation_driver_evidence.rs`. This is a design contract, not an existing callable interface.

# Does not own

This file does not own Book or tenancy membership, legal qualification, funds custody, accounting recognition, ledger posting, or the mutable records maintained by an external owner; no live communications, procurement execution, transfer of funds, physical controls or stock/financial effects.

# Invariants

Send approved exact basis and lineage; reject incompatible units or repeated source allocation

# Integration

~~~text
approved charges and Costing receipts
   ↓
Purchases allocation driver evidence contract
   ↓
cost, variance and reconciliation readers
~~~

# Scalability

No semantic limit is imposed on valid Purchases records. Page or stream at a pinned snapshot within caller policy budgets; incomplete results carry continuation or explicit coverage

# Determinism

Pin input revisions and effective instants; order by source cost line, object and accepted result edition. Do not use runtime wall-clock order as a business revision. Preserve historical editions after correction

# Resource safety

Use safe Rust and checked arithmetic. Bound temporary buffers and locks; never hold a write lock through external work. Cancel at durable boundaries, and reconcile already-dispatched requests by original scoped ID

# Errors

Distinguish InvalidInput, ScopeDenied, StaleRevision, Conflict, Unsupported and OutcomeUnknown. Surface qualified rejections separately from absent evidence or disconnected providers; report no confirmed effect until its owner receipt is known

# Serialization

Use versioned serialization for exact compatible cost components, allocation and qualified result. Carry exact quantities and explicit units, UTC instants with origin timezone where relevant, and stable IDs without lossy normalization. Preserve unknown separately from zero and absent

# Testing

**Proposed; NotRun.** Rev176 named scenario (NotRun): Lot and costs stay linked. Receive 10 measured units, accept 9, hold 1. Match only eligible lots and exact units. An independently accepted USD 5 cost component without refreshed cost aggregate does not prove the total. Supplier serial/lot mismatch blocks conversion even when numbers match. Exercise the archived allocation driver evidence invariant under that exact scoped evidence; check unknown and wrong-scope proof independently and record no dependent effect

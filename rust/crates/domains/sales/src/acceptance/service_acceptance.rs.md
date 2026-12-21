<!-- Sales service acceptance contract; planned design only, no implementation claimed. -->

# Ownership

This file owns service acceptance for Sales `acceptance`. Planned Rust target: `src/acceptance/service_acceptance.rs`. This is a design contract, not an existing callable interface.

# Does not own

This file does not own Book or tenancy membership, legal qualification, funds custody, accounting recognition, ledger posting, or the mutable records maintained by an external owner; no live communications, procurement execution, transfer of funds, physical controls or stock/financial effects.

# Invariants

Bind accepted service evidence and time basis to independently qualified delivery; plan is not actual

# Integration

~~~text
qualified customer or representative and service evidence
   ↓
Sales service acceptance contract
   ↓
accepted performance readers
~~~

# Scalability

No semantic limit is imposed on valid Sales records. Page or stream at a pinned snapshot within caller policy budgets; incomplete results carry continuation or explicit coverage

# Determinism

Pin input revisions and effective instants; order by obligation, line and receipt ID. Do not use runtime wall-clock order as a business revision. Preserve historical editions after correction

# Resource safety

Use safe Rust and checked arithmetic. Bound temporary buffers and locks; never hold a write lock through external work. Cancel at durable boundaries, and reconcile already-dispatched requests by original scoped ID

# Errors

Distinguish InvalidInput, ScopeDenied, StaleRevision, Conflict, Unsupported and OutcomeUnknown. Surface qualified rejections separately from absent evidence or disconnected providers; report no confirmed effect until its owner receipt is known

# Serialization

Use versioned serialization for obligation edition, line, exact units and acceptance kind. Carry exact quantities and explicit units, UTC instants with origin timezone where relevant, and stable IDs without lossy normalization. Preserve unknown separately from zero and absent

# Testing

**Proposed; NotRun.** Rev176 named scenario (NotRun): Shipment, delivery and acceptance. Order ten units; owner proves eight dispatched, seven delivered, six accepted and one refused. Show six accepted and four remaining unless independently released; shipment is not delivery or acceptance. Replaying receipt does not increase any count. Exercise the archived service acceptance invariant under that exact scoped evidence; check unknown and wrong-scope proof independently and record no dependent effect

<!-- Sales ownership transfer reference contract; planned design only, no implementation claimed. -->

# Ownership

This file owns ownership transfer reference for Sales `consignment`. Planned Rust target: `src/consignment/ownership_transfer_reference.rs`. This is a design contract, not an existing callable interface.

# Does not own

This file does not own Book or tenancy membership, legal qualification, funds custody, accounting recognition, ledger posting, or the mutable records maintained by an external owner; no live communications, procurement execution, transfer of funds, physical controls or stock/financial effects.

# Invariants

Record competent transfer evidence independently of shipment, acceptance or settlement

# Integration

~~~text
qualified title/possession records and commercial agreement
   ↓
Sales ownership transfer reference contract
   ↓
consignment store and evidence readers
~~~

# Scalability

No semantic limit is imposed on valid Sales records. Page or stream at a pinned snapshot within caller policy budgets; incomplete results carry continuation or explicit coverage

# Determinism

Pin input revisions and effective instants; order by consignment line, occurrence and accepted authority version. Do not use runtime wall-clock order as a business revision. Preserve historical editions after correction

# Resource safety

Use safe Rust and checked arithmetic. Bound temporary buffers and locks; never hold a write lock through external work. Cancel at durable boundaries, and reconcile already-dispatched requests by original scoped ID

# Errors

Distinguish InvalidInput, ScopeDenied, StaleRevision, Conflict, Unsupported and OutcomeUnknown. Surface qualified rejections separately from absent evidence or disconnected providers; report no confirmed effect until its owner receipt is known

# Serialization

Use versioned serialization for item/lot, parties, exact units, acceptance, ownership and settlement refs. Carry exact quantities and explicit units, UTC instants with origin timezone where relevant, and stable IDs without lossy normalization. Preserve unknown separately from zero and absent

# Testing

**Proposed; NotRun.** Rev176 named scenario (NotRun): Consignment title and commission. Receive ten units in custody without title, sell six and document four still unsold. Only separately qualified title evidence changes title. Commission basis uses approved exact six-unit sale under pinned terms; commission approved, paid and posted outcomes stay separate. Exercise the archived ownership transfer reference invariant under that exact scoped evidence; check unknown and wrong-scope proof independently and record no dependent effect

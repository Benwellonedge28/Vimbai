<!-- Sales sales case closed contract; planned design only, no implementation claimed. -->

# Ownership

This file owns sales case closed for Sales `events`. Planned Rust target: `src/events/sales_case_closed.rs`. This is a design contract, not an existing callable interface.

# Does not own

This file does not own Book or tenancy membership, legal qualification, funds custody, accounting recognition, ledger posting, or the mutable records maintained by an external owner; no live communications, procurement execution, transfer of funds, physical controls or stock/financial effects.

# Invariants

Emit qualified closure result plus unresolved independent owners where applicable, not blanket completed/paid

# Integration

~~~text
qualified durable Sales facts
   ↓
Sales sales case closed contract
   ↓
authorized event consumers
~~~

# Scalability

No semantic limit is imposed on valid Sales records. Page or stream at a pinned snapshot within caller policy budgets; incomplete results carry continuation or explicit coverage

# Determinism

Pin input revisions and effective instants; order by qualified aggregate sequence and event ID. Do not use runtime wall-clock order as a business revision. Preserve historical editions after correction

# Resource safety

Use safe Rust and checked arithmetic. Bound temporary buffers and locks; never hold a write lock through external work. Cancel at durable boundaries, and reconcile already-dispatched requests by original scoped ID

# Errors

Distinguish InvalidInput, ScopeDenied, StaleRevision, Conflict, Unsupported and OutcomeUnknown. Surface qualified rejections separately from absent evidence or disconnected providers; report no confirmed effect until its owner receipt is known

# Serialization

Use versioned serialization for event ID and kind, scope, fact revision and causal operation. Carry exact quantities and explicit units, UTC instants with origin timezone where relevant, and stable IDs without lossy normalization. Preserve unknown separately from zero and absent

# Testing

**Proposed; NotRun.** Rev176 named scenario (NotRun): Outbox crash and replay. Commit one order and its outbox event then stop before publish. Resume at original sequence and duplicate event delivery; observe one order, one logical event, no implicit invoice, and no consumer-effect assertion merely from broker ack. Exercise the archived sales case closed invariant under that exact scoped evidence; check unknown and wrong-scope proof independently and record no dependent effect

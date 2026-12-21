<!-- Sales closure contract; planned design only, no implementation claimed. -->

# Ownership

This file owns closure for Sales `after_sales`. Planned Rust target: `src/after_sales/closure.rs`. This is a design contract, not an existing callable interface.

# Does not own

This file does not own Book or tenancy membership, legal qualification, funds custody, accounting recognition, ledger posting, or the mutable records maintained by an external owner; no live external communications, procurement execution, transfer of funds, physical controls or stock/financial effects.

# Invariants

Close support scope only after eligible resolutions; no implicit financial settlement or warranty approval

# Integration

~~~text
approved support and independent owner evidence
   ↓
Sales closure contract
   ↓
qualified after-sale reviews
~~~

# Scalability

No semantic limit is imposed on valid Sales records. Page or stream at a pinned snapshot within caller policy budgets; incomplete results carry continuation or explicit coverage

# Determinism

Pin input revisions and effective instants; order by case revision and original event ID. Do not use runtime wall-clock order as a business revision. Preserve historical editions after correction

# Resource safety

Use safe Rust and checked arithmetic. Bound temporary buffers and locks; never hold a write lock through external work. Cancel at durable boundaries, and reconcile already-dispatched requests by original scoped ID

# Errors

Distinguish InvalidInput, ScopeDenied, StaleRevision, Conflict, Unsupported and OutcomeUnknown. Surface qualified rejections separately from absent evidence or disconnected providers; report no confirmed effect until its owner receipt is known

# Serialization

Use versioned serialization for case scope, original line, source IDs and disposition. Carry exact quantities and explicit units, UTC instants with origin timezone where relevant, and stable IDs without lossy normalization. Preserve unknown separately from zero and absent

# Testing

**Proposed; NotRun.** Rev176 named scenario (NotRun): Returns and exchanges. Receive only one of two authorized return units and reject a second same-line over-return. Keep one returned, one pending, no inferred restock. Replacement order and credit note stay distinct; a credit note does not settle a refund. Check the archived closure invariant at this exact owner boundary. Assert that missing or incompatible proof does not qualify a new dependent effect

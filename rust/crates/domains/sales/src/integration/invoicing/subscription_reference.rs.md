<!-- Sales subscription reference contract; planned design only, no implementation claimed. -->

# Ownership

This file owns subscription reference for Sales `integration/invoicing`. Planned Rust target: `src/integration/invoicing/subscription_reference.rs`. This is a design contract, not an existing callable interface.

# Does not own

This file does not own Book or tenancy membership, legal qualification, funds custody, accounting recognition, ledger posting, or the mutable records maintained by an external owner; no live communications, procurement execution, transfer of funds, physical controls or stock/financial effects.

# Invariants

Link independent recurring issuer schedule and instance revision without activating entitlement

# Integration

~~~text
Sales facts and approved neighboring authorities
   ↓
Sales subscription reference contract
   ↓
authorized domain port and response reader
~~~

# Scalability

No semantic limit is imposed on valid Sales records. Page or stream at a pinned snapshot within caller policy budgets; incomplete results carry continuation or explicit coverage

# Determinism

Pin input revisions and effective instants; order by operation and authoritative source revision. Do not use runtime wall-clock order as a business revision. Preserve historical editions after correction

# Resource safety

Use safe Rust and checked arithmetic. Bound temporary buffers and locks; never hold a write lock through external work. Cancel at durable boundaries, and reconcile already-dispatched requests by original scoped ID

# Errors

Distinguish InvalidInput, ScopeDenied, StaleRevision, Conflict, Unsupported and OutcomeUnknown. Surface qualified rejections separately from absent evidence or disconnected providers; report no confirmed effect until its owner receipt is known

# Serialization

Use versioned serialization for scope, canonical request ID, independent authority receipt type and version. Carry exact quantities and explicit units, UTC instants with origin timezone where relevant, and stable IDs without lossy normalization. Preserve unknown separately from zero and absent

# Testing

**Proposed; NotRun.** Rev176 named scenario (NotRun): Independent recognition and settlement. Given ten ordered units, six accepted, an issued invoice for six and a local paid marker with no independently qualified settlement or posting receipt, display those independently. Do not recreate invoice on lost reply; use the original ID. An equal amount from unrelated Book cannot qualify. Exercise the archived subscription reference invariant under that exact scoped evidence; check unknown and wrong-scope proof independently and record no dependent effect

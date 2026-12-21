<!-- Sales temporal inputs contract; planned design only, no implementation claimed. -->

# Ownership

This file owns temporal inputs for Sales `foundation`. Planned Rust target: `src/foundation/temporal_inputs.rs`. This is a design contract, not an existing callable interface.

# Does not own

This file does not own Book or tenancy membership, legal qualification, funds custody, accounting recognition, ledger posting, or the mutable records maintained by an external owner; no live communications, procurement execution, transfer of funds, physical controls or stock/financial effects.

# Invariants

Preserve instant, civil date, timezone and explicit half-open effective windows; expiry must not rely on cleanup frequency

# Integration

~~~text
scoped sales applications and qualified authorities
   ↓
Sales temporal inputs contract
   ↓
Sales commands and integration ports
~~~

# Scalability

No semantic limit is imposed on valid Sales records. Page or stream at a pinned snapshot within caller policy budgets; incomplete results carry continuation or explicit coverage

# Determinism

Pin input revisions and effective instants; order by scoped identity and accepted revision. Do not use runtime wall-clock order as a business revision. Preserve historical editions after correction

# Resource safety

Use safe Rust and checked arithmetic. Bound temporary buffers and locks; never hold a write lock through external work. Cancel at durable boundaries, and reconcile already-dispatched requests by original scoped ID

# Errors

Distinguish InvalidInput, ScopeDenied, StaleRevision, Conflict, Unsupported and OutcomeUnknown. Surface qualified rejections separately from absent evidence or disconnected providers; report no confirmed effect until its owner receipt is known

# Serialization

Use versioned serialization for scope, type, operation, expected version and outcome. Carry exact quantities and explicit units, UTC instants with origin timezone where relevant, and stable IDs without lossy normalization. Preserve unknown separately from zero and absent

# Testing

**Proposed; NotRun.** Rev176 named scenario (NotRun): Book and customer scope. Configure Personal, Household, Community, Hustle, Sole Trader and Company with independent authorized grants. One matching customer label in another tenant must not resolve. Revoked caller cannot view a prior receipt by replay even if original operation is known. Exercise the archived temporal inputs invariant under that exact scoped evidence; check unknown and wrong-scope proof independently and record no dependent effect

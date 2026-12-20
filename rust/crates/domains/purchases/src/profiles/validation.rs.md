<!-- Purchases validation contract; planned design only, no implementation claimed. -->

# Ownership

This file owns validation for Purchases `profiles`. Planned Rust target: `src/profiles/validation.rs`. This is a design contract, not an existing callable interface.

# Does not own

This file does not own Book or tenancy membership, legal qualification, funds custody, accounting recognition, ledger posting, or the mutable records maintained by an external owner; no live communications, procurement execution, transfer of funds, physical controls or stock/financial effects.

# Invariants

Check profile context and prerequisites without replacing authorizations or financial policies

# Integration

~~~text
authorized Book, users and configured capability owners
   ↓
Purchases validation contract
   ↓
universal Purchases workflows
~~~

# Scalability

No semantic limit is imposed on valid Purchases records. Page or stream at a pinned snapshot within caller policy budgets; incomplete results carry continuation or explicit coverage

# Determinism

Pin input revisions and effective instants; order by Book, profile and qualified effective edition. Do not use runtime wall-clock order as a business revision. Preserve historical editions after correction

# Resource safety

Use safe Rust and checked arithmetic. Bound temporary buffers and locks; never hold a write lock through external work. Cancel at durable boundaries, and reconcile already-dispatched requests by original scoped ID

# Errors

Distinguish InvalidInput, ScopeDenied, StaleRevision, Conflict, Unsupported and OutcomeUnknown. Surface qualified rejections separately from absent evidence or disconnected providers; report no confirmed effect until its owner receipt is known

# Serialization

Use versioned serialization for profile edition, scope, capabilities and authorization status. Carry exact quantities and explicit units, UTC instants with origin timezone where relevant, and stable IDs without lossy normalization. Preserve unknown separately from zero and absent

# Testing

**Proposed; NotRun.** Rev176 named scenario (NotRun): Profile is not authority. Exercise Personal, Household, Community, Hustle, Sole Trader and Company under explicit grants and shared receipt/matching lifecycle. Same-owner profile change retains original evidence. Company incorporation cannot share grant or automatically migrate liability, and optional capabilities never confer posting or payment rights. Exercise the archived validation invariant under that exact scoped evidence; check unknown and wrong-scope proof independently and record no dependent effect

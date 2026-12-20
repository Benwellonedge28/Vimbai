<!-- Purchases service charge reference contract; planned design only, no implementation claimed. -->

# Ownership

This file owns service charge reference for Purchases `supplementary_charges`. Planned Rust target: `src/supplementary_charges/service_charge_reference.rs`. This is a design contract, not an existing callable interface.

# Does not own

This file does not own Book or tenancy membership, legal qualification, funds custody, accounting recognition, ledger posting, or the mutable records maintained by an external owner; no live communications, procurement execution, transfer of funds, physical controls or stock/financial effects.

# Invariants

Store eligible separate service charge with explicit contract scope and independently accepted proof

# Integration

~~~text
approved charge source and owner allocations
   ↓
Purchases service charge reference contract
   ↓
Purchases cost evidence readers
~~~

# Scalability

No semantic limit is imposed on valid Purchases records. Page or stream at a pinned snapshot within caller policy budgets; incomplete results carry continuation or explicit coverage

# Determinism

Pin input revisions and effective instants; order by charge ID and qualified allocation version. Do not use runtime wall-clock order as a business revision. Preserve historical editions after correction

# Resource safety

Use safe Rust and checked arithmetic. Bound temporary buffers and locks; never hold a write lock through external work. Cancel at durable boundaries, and reconcile already-dispatched requests by original scoped ID

# Errors

Distinguish InvalidInput, ScopeDenied, StaleRevision, Conflict, Unsupported and OutcomeUnknown. Surface qualified rejections separately from absent evidence or disconnected providers; report no confirmed effect until its owner receipt is known

# Serialization

Use versioned serialization for charge identity, amount/currency, scope and allocated share. Carry exact quantities and explicit units, UTC instants with origin timezone where relevant, and stable IDs without lossy normalization. Preserve unknown separately from zero and absent

# Testing

**Proposed; NotRun.** Rev176 named scenario (NotRun): Charge and discount basis. USD 0.03 authorized shared charge allocated USD 0.01 and USD 0.02 on the approved exact basis must sum once. Do not net unrelated currency or duplicate supplementary charge already included in unit price. Released retention and qualified rebate do not prove settled money. Exercise the archived service charge reference invariant under that exact scoped evidence; check unknown and wrong-scope proof independently and record no dependent effect

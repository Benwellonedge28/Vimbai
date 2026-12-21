<!-- Sales trade restriction reference contract; planned design only, no implementation claimed. -->

# Ownership

This file owns trade restriction reference for Sales `international`. Planned Rust target: `src/international/trade_restriction_reference.rs`. This is a design contract, not an existing callable interface.

# Does not own

This file does not own Book or tenancy membership, legal qualification, funds custody, accounting recognition, ledger posting, or the mutable records maintained by an external owner; no live communications, procurement execution, transfer of funds, physical controls or stock/financial effects.

# Invariants

Keep required authority constraint and valid reference; unknown treated unresolved, no advice on avoidance

# Integration

~~~text
qualified border, taxation and commercial evidence owners
   ↓
Sales trade restriction reference contract
   ↓
restricted international order readers
~~~

# Scalability

No semantic limit is imposed on valid Sales records. Page or stream at a pinned snapshot within caller policy budgets; incomplete results carry continuation or explicit coverage

# Determinism

Pin input revisions and effective instants; order by jurisdiction scope and authority effective edition. Do not use runtime wall-clock order as a business revision. Preserve historical editions after correction

# Resource safety

Use safe Rust and checked arithmetic. Bound temporary buffers and locks; never hold a write lock through external work. Cancel at durable boundaries, and reconcile already-dispatched requests by original scoped ID

# Errors

Distinguish InvalidInput, ScopeDenied, StaleRevision, Conflict, Unsupported and OutcomeUnknown. Surface qualified rejections separately from absent evidence or disconnected providers; report no confirmed effect until its owner receipt is known

# Serialization

Use versioned serialization for jurisdiction/version, qualified refs, exact currencies and status. Carry exact quantities and explicit units, UTC instants with origin timezone where relevant, and stable IDs without lossy normalization. Preserve unknown separately from zero and absent

# Testing

**Proposed; NotRun.** Rev176 named scenario (NotRun): Intercompany and nonmonetary scope. Create separate reciprocal sale and purchase evidence of the same nominal amount but in incompatible currencies; reconcile no payable or settlement until qualified matching exists. Represent USD cash and measured commodity consideration separately; a valuation alone proves neither transfer nor recognition. Exercise the archived trade restriction reference invariant under that exact scoped evidence; check unknown and wrong-scope proof independently and record no dependent effect

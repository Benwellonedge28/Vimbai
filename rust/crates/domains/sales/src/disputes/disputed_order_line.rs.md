<!-- Sales disputed order line contract; planned design only, no implementation claimed. -->

# Ownership

This file owns disputed order line for Sales `disputes`. Planned Rust target: `src/disputes/disputed_order_line.rs`. This is a design contract, not an existing callable interface.

# Does not own

This file does not own Book or tenancy membership, legal qualification, funds custody, accounting recognition, ledger posting, or the mutable records maintained by an external owner; no live external communications, procurement execution, transfer of funds, physical controls or stock/financial effects.

# Invariants

Link preserved order and line revision; a whole-order dispute cannot implicitly stop other rights

# Integration

~~~text
authorized claims, independently verified sources and review
   ↓
Sales disputed order line contract
   ↓
restricted dispute reads and qualification
~~~

# Scalability

No semantic limit is imposed on valid Sales records. Page or stream at a pinned snapshot within caller policy budgets; incomplete results carry continuation or explicit coverage

# Determinism

Pin input revisions and effective instants; order by case revision and accepted decision order. Do not use runtime wall-clock order as a business revision. Preserve historical editions after correction

# Resource safety

Use safe Rust and checked arithmetic. Bound temporary buffers and locks; never hold a write lock through external work. Cancel at durable boundaries, and reconcile already-dispatched requests by original scoped ID

# Errors

Distinguish InvalidInput, ScopeDenied, StaleRevision, Conflict, Unsupported and OutcomeUnknown. Surface qualified rejections separately from absent evidence or disconnected providers; report no confirmed effect until its owner receipt is known

# Serialization

Use versioned serialization for case ID, line scope, typed disputed quantity/amount and owner dispositions. Carry exact quantities and explicit units, UTC instants with origin timezone where relevant, and stable IDs without lossy normalization. Preserve unknown separately from zero and absent

# Testing

**Proposed; NotRun.** Rev176 named scenario (NotRun): Project and warranty evidence. Deliver ten milestone units and obtain approval for eight; send billing input for eight only under qualified terms. A later warranty request for one unit is not authorized repair, replacement, credit or refund. A case closure doesn't settle it. Check the archived disputed order line invariant at this exact owner boundary. Assert that missing or incompatible proof does not qualify a new dependent effect

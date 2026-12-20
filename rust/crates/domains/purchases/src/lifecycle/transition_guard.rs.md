<!-- Purchases transition guard contract; planned design only, no implementation claimed. -->

# Ownership

This file owns transition guard for Purchases `lifecycle`. Planned Rust target: `src/lifecycle/transition_guard.rs`. This is a design contract, not an existing callable interface.

# Does not own

This file does not own Book or tenancy membership, legal qualification, funds custody, accounting recognition, ledger posting, or the mutable records maintained by an external owner; no live external communications, procurement execution, transfer of funds, physical controls or stock/financial effects.

# Invariants

Reject stale/incompatible evidence and unknown mandatory conditions without side effects

# Integration

~~~text
Purchases commands and independently qualified owner facts
   ↓
Purchases transition guard contract
   ↓
lifecycle and read projections
~~~

# Scalability

No semantic limit is imposed on valid Purchases records. Page or stream at a pinned snapshot within caller policy budgets; incomplete results carry continuation or explicit coverage

# Determinism

Pin input revisions and effective instants; order by aggregate revision and causal operation. Do not use runtime wall-clock order as a business revision. Preserve historical editions after correction

# Resource safety

Use safe Rust and checked arithmetic. Bound temporary buffers and locks; never hold a write lock through external work. Cancel at durable boundaries, and reconcile already-dispatched requests by original scoped ID

# Errors

Distinguish InvalidInput, ScopeDenied, StaleRevision, Conflict, Unsupported and OutcomeUnknown. Surface qualified rejections separately from absent evidence or disconnected providers; report no confirmed effect until its owner receipt is known

# Serialization

Use versioned serialization for purchase edition, per-authority state and durable outcome. Carry exact quantities and explicit units, UTC instants with origin timezone where relevant, and stable IDs without lossy normalization. Preserve unknown separately from zero and absent

# Testing

**Proposed; NotRun.** Rev176 named scenario (NotRun): Purchase confirmation and independent posting. After local approval, owner accepted invoice is evidenced but posting outcome unknown. Purchases shows approved and not yet confirmed posted, with no payment inferred. Recover by original bill/operation ID before reissue; new custody/stock/liability changes require their own receipts. Check the archived transition guard invariant at this exact owner boundary. Assert that missing or incompatible proof does not qualify a new dependent effect

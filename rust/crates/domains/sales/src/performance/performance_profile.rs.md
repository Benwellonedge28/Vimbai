<!-- Sales performance profile contract; planned design only, no implementation claimed. -->

# Ownership

This file owns performance profile for Sales `performance`. Planned Rust target: `src/performance/performance_profile.rs`. This is a design contract, not an existing callable interface.

# Does not own

This file does not own Book or tenancy membership, legal qualification, funds custody, accounting recognition, ledger posting, or the mutable records maintained by an external owner; no live communications, procurement execution or stock/financial effects.

# Invariants

Declare workload measurement and percentile/coverage without making performance guarantees

# Integration

~~~text
authorized large workloads and stable owner references
   ↓
Sales performance profile contract
   ↓
Sales batch, streaming and projection readers
~~~

# Scalability

No semantic limit is imposed on valid Sales records. Page or stream at a pinned snapshot within caller policy budgets; incomplete results carry continuation or explicit coverage

# Determinism

Pin input revisions and effective instants; order by snapshot, stable key and callback receipts. Do not use runtime wall-clock order as a business revision. Preserve historical editions after correction

# Resource safety

Use safe Rust and checked arithmetic. Bound temporary buffers and locks; never hold a write lock through external work. Cancel at durable boundaries, and reconcile already-dispatched requests by original scoped ID

# Errors

Distinguish InvalidInput, ScopeDenied, StaleRevision, Conflict, Unsupported and OutcomeUnknown. Surface qualified rejections separately from absent evidence or disconnected providers; report no confirmed effect until its owner receipt is known

# Serialization

Use versioned serialization for authorized operation, watermark, resource budget and partial outcome. Carry exact quantities and explicit units, UTC instants with origin timezone where relevant, and stable IDs without lossy normalization. Preserve unknown separately from zero and absent

# Testing

**Proposed; NotRun.** Scenario anchor—not runtime evidence: Bounded but complete batch. Process large basket/order with declared work budget and stop after first checkpoint. Resume eligible snapshot at original scoped cursor; no lost or duplicate lines, and unprocessed remainder is visible rather than silently truncated. Check the performance profile boundary against the named owner proof.

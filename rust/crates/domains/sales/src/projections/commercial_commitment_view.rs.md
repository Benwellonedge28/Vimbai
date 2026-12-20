<!-- Sales commercial commitment view contract; planned design only, no implementation claimed. -->

# Ownership

This file owns commercial commitment view for Sales `projections`. Planned Rust target: `src/projections/commercial_commitment_view.rs`. This is a design contract, not an existing callable interface.

# Does not own

This file does not own Book or tenancy membership, legal qualification, funds custody, accounting recognition, ledger posting, or the mutable records maintained by an external owner; no live communications, procurement execution or stock/financial effects.

# Invariants

Project outstanding committed units and dates independent of stock or accounting

# Integration

~~~text
qualified facts and owner receipts
   ↓
Sales commercial commitment view contract
   ↓
Sales and authorized reporting reads
~~~

# Scalability

No semantic limit is imposed on valid Sales records. Page or stream at a pinned snapshot within caller policy budgets; incomplete results carry continuation or explicit coverage

# Determinism

Pin input revisions and effective instants; order by stable source sequence and readable key. Do not use runtime wall-clock order as a business revision. Preserve historical editions after correction

# Resource safety

Use safe Rust and checked arithmetic. Bound temporary buffers and locks; never hold a write lock through external work. Cancel at durable boundaries, and reconcile already-dispatched requests by original scoped ID

# Errors

Distinguish InvalidInput, ScopeDenied, StaleRevision, Conflict, Unsupported and OutcomeUnknown. Surface qualified rejections separately from absent evidence or disconnected providers; report no confirmed effect until its owner receipt is known

# Serialization

Use versioned serialization for snapshot/watermark, scope, coverage and independent evidence states. Carry exact quantities and explicit units, UTC instants with origin timezone where relevant, and stable IDs without lossy normalization. Preserve unknown separately from zero and absent

# Testing

**Proposed; NotRun.** Scenario anchor—not runtime evidence: Snapshot correctness. Page a currency-specific approved projection at fixed watermark and record independent settlement while reading. Existing cursor retains original authorized snapshot, new query sees qualified changes; missing cost remains unknown, not zero. Check the commercial commitment view boundary against the named owner proof.

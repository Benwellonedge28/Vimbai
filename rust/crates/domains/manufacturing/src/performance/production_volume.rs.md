<!-- Manufacturing production volume contract; planned design only, no implementation claimed. -->

# Ownership

This file owns production volume for Manufacturing `performance`. Planned Rust target: `src/performance/production_volume.rs`. This is a design contract, not an existing callable interface.

# Does not own

This file does not own Book or tenancy membership, legal qualification, funds custody, accounting recognition, ledger posting, or the mutable records maintained by an external owner; no live communications, equipment, process or vehicle control, technical procedures, physical handling, custody, stock or financial effects.

# Invariants

Count qualified offline/actual output with unit and cutoff, not released or stocked by implication

# Integration

~~~text
approved civilian aggregate facts and declared basis
   ↓
Manufacturing production volume contract
   ↓
authorized reporting projection
~~~

# Scalability

No semantic limit is imposed on valid Manufacturing records. Page or stream at a pinned snapshot within caller policy budgets; incomplete results carry continuation or explicit coverage

# Determinism

Pin input revisions and effective instants; order by metric, scope and cutoff. Do not use runtime wall-clock order as a business revision. Preserve historical editions after correction

# Resource safety

Use safe Rust and checked arithmetic. Bound temporary buffers and locks; never hold a write lock through external work. Cancel at durable boundaries, and reconcile already-dispatched requests by original scoped ID

# Errors

Distinguish InvalidInput, ScopeDenied, StaleRevision, Conflict, Unsupported and OutcomeUnknown. Surface qualified rejections separately from absent evidence or disconnected providers; report no confirmed effect until its owner receipt is known

# Serialization

Use versioned serialization for qualified version, period, compatible units, aggregate coverage and status. Carry exact quantities and explicit units, UTC instants with origin timezone where relevant, and stable IDs without lossy normalization. Preserve unknown separately from zero and absent

# Testing

**Proposed; NotRun.** Scenario anchor—not runtime evidence: Zero versus unknown coverage. Use compatible authorized aggregate totals with one missing observation and one verified zero. Report zero for its observed portion, incomplete coverage for missing, and don't extrapolate or call waste recycled without the separate owner receipt. Check the production volume boundary against the named owner proof.

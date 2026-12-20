<!-- Congestion observation; planned design only, no implementation claimed. -->

# Ownership

This file owns congestion observation for Transport `tracking`. The pinned owner design declares `src/tracking/congestion_observation.rs` at line 1792.

# Does not own

This file does not own Book or tenancy membership, legal qualification, funds custody, accounting recognition, ledger posting, or the mutable records maintained by an external owner.

# Invariants

Use aggregate qualification and coverage along owned civilian routes; no individual location disclosure. Treat requested, planned, owner-accepted and evidenced actual outcomes as distinct. Every match and write stays within authorized tenant, Book and operator scope.

# Integration

~~~text
authorized civilian observation providers
   ↓
Congestion observation
   ↓
purpose-limited tracker and event readers
~~~

# Scalability

No semantic limit is imposed on valid Transport records. Page or stream at a pinned snapshot within caller policy budgets; incomplete results carry continuation or explicit coverage.

# Determinism

Pin input revisions and effective instants; order by resource, source epoch and accepted sequence. Do not use runtime wall-clock order as a business revision. Preserve historical editions after correction.

# Resource safety

Use safe Rust and checked arithmetic. Bound temporary buffers and locks; never hold a write lock through external work. Cancel at durable boundaries, and reconcile already-dispatched requests by original scoped ID.

# Errors

Distinguish InvalidInput, ScopeDenied, StaleRevision, Conflict, Unsupported and OutcomeUnknown. Surface qualified rejections separately from absent evidence or disconnected providers; report no confirmed effect until its owner receipt is known.

# Serialization

Use versioned serialization for opaque resource ID, observed/received time, authorized position granularity and evidence quality. Carry exact quantities and explicit units, UTC instants with origin timezone where relevant, and stable IDs without lossy normalization. Preserve unknown separately from zero and absent.

# Testing

**Proposed; NotRun.** Scope and delayed readings. Deduplicate the same device sequence from the same installation epoch; reject different content on the same key. Preserve late approved history without rolling back most recent valid view. Hide precise location from unrelated Book; missing samples yield coverage gap, not zero or normal. For congestion observation, use the following isolated fixture assertion: Record an estimate and independently evidenced actual for the same scoped object. Equal numeric values must not elevate the estimate or double-count the qualified result.

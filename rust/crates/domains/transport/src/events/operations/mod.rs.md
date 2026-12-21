<!-- Events operations interface boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns the scoped events operations public surface, including fuel_consumed.rs, incident_recorded.rs, inspection_failed.rs, maintenance_required.rs, passenger_boarded.rs. The pinned owner design declares `src/events/operations/mod.rs` at line 2825.

# Does not own

This file does not own Book or tenancy membership, legal qualification, funds custody, accounting recognition, ledger posting, or the mutable records maintained by an external owner.

# Invariants

Export stable approved interfaces for `fuel_consumed.rs`, `incident_recorded.rs`, `inspection_failed.rs`, `maintenance_required.rs`, `passenger_boarded.rs`. Module registration must neither create records nor choose defaults for missing authorities. Treat requested, planned, owner-accepted and evidenced actual outcomes as distinct. Every match and write stays within authorized tenant, Book and operator scope.

# Integration

~~~text
committed Transport facts and owner receipts
   ↓
Events operations interface boundary
   ↓
authorized event consumers
~~~

# Scalability

No semantic limit is imposed on valid Transport records. Page or stream at a pinned snapshot within caller policy budgets; incomplete results carry continuation or explicit coverage.

# Determinism

Pin input revisions and effective instants; order by aggregate revision and qualified event ID. Do not use runtime wall-clock order as a business revision. Preserve historical editions after correction.

# Resource safety

Use safe Rust and checked arithmetic. Bound temporary buffers and locks; never hold a write lock through external work. Cancel at durable boundaries, and reconcile already-dispatched requests by original scoped ID.

# Errors

Distinguish InvalidInput, ScopeDenied, StaleRevision, Conflict, Unsupported and OutcomeUnknown. Surface qualified rejections separately from absent evidence or disconnected providers; report no confirmed effect until its owner receipt is known.

# Serialization

Use versioned serialization for event kind, scope, stable event and fact revision, outcome. Carry exact quantities and explicit units, UTC instants with origin timezone where relevant, and stable IDs without lossy normalization. Preserve unknown separately from zero and absent.

# Testing

**Proposed; NotRun.** Committed event versus delivery. Commit one reservation, restart before outbox send, and replay delivery. Exactly one business reservation exists and consumers deduplicate by committed event ID. A publisher acknowledgment proves neither consumer action nor posted revenue. For events operations, use the following isolated fixture assertion: Import the named documented public surface for fuel_consumed.rs, incident_recorded.rs, inspection_failed.rs, maintenance_required.rs, passenger_boarded.rs in a synthetic fixture. Observe no owner effects from import. The actual case call returns a typed result under its original scope without substituting missing owner evidence.

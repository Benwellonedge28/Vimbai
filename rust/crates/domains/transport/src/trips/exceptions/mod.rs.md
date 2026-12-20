<!-- Src Trips Exceptions composition contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the declared module boundary and its named canonical children: `breakdown.rs`, `cancellation.rs`, `delay.rs`, `diversion.rs`, `interruption.rs`, `replacement.rs`. The pinned owner design declares `src/trips/exceptions/mod.rs` at line 957.

# Does not own

This file does not own Book or tenancy membership, legal qualification, funds custody, accounting recognition, ledger posting, or the mutable records maintained by an external owner.

# Invariants

Export stable approved interfaces for `breakdown.rs`, `cancellation.rs`, `delay.rs`, `diversion.rs`, `interruption.rs`, `replacement.rs`. Module registration must neither create records nor choose defaults for missing authorities. Treat requested, planned, owner-accepted and evidenced actual outcomes as distinct. Every match and write stays within authorized tenant, Book and operator scope. Preserve child authority for `breakdown.rs`, `cancellation.rs`, `delay.rs`, `diversion.rs`, `interruption.rs`, `replacement.rs`; declaring these interfaces does not accept a record or create an owner effect.

# Integration

~~~text
accepted assignment and qualified trip observations
   ↓
Src Trips Exceptions composition contract
   ↓
closure and reporting readers
~~~

# Scalability

No semantic limit is imposed on valid Transport records. Page or stream at a pinned snapshot within caller policy budgets; incomplete results carry continuation or explicit coverage.

# Determinism

Pin input revisions and effective instants; order by trip ID, event sequence and immutable evidence ID. Do not use runtime wall-clock order as a business revision. Preserve historical editions after correction.

# Resource safety

Use safe Rust and checked arithmetic. Bound temporary buffers and locks; never hold a write lock through external work. Cancel at durable boundaries, and reconcile already-dispatched requests by original scoped ID.

# Errors

Distinguish InvalidInput, ScopeDenied, StaleRevision, Conflict, Unsupported and OutcomeUnknown. Surface qualified rejections separately from absent evidence or disconnected providers; report no confirmed effect until its owner receipt is known.

# Serialization

Use versioned serialization for trip ID, route revision, service occurrence, progress evidence and exception refs. Carry exact quantities and explicit units, UTC instants with origin timezone where relevant, and stable IDs without lossy normalization. Preserve unknown separately from zero and absent.

# Testing

**Proposed; NotRun.** **Planned service and partial completion.** Publish one service occurrence and accept evidence for 7 of 10 requested units. Keep 3 outstanding, retain completed units through a later cancellation and leave billing, settlement and posting unknown absent their independent receipts. Independently exercise the boundary with `breakdown.rs`, `cancellation.rs`, `delay.rs`, `diversion.rs`, `interruption.rs`, `replacement.rs`. Remove a prerequisite from the synthetic manifest: report incomplete data without substituting a different child result or creating a source effect.

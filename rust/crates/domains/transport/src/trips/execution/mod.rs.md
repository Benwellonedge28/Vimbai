<!-- Src Trips Execution interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `checkpoint.rs`, `completion.rs`, `departure.rs`, `destination_arrival.rs`, `preparation.rs`, `progress.rs`, `stop_arrival.rs`, `stop_departure.rs`. The pinned owner design declares `src/trips/execution/mod.rs` at line 946.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Export stable approved interfaces for `checkpoint.rs`, `completion.rs`, `departure.rs`, `destination_arrival.rs`, `preparation.rs`, `progress.rs`, `stop_arrival.rs`, `stop_departure.rs`. Module registration must neither create records nor choose defaults for missing authorities. Treat requested, planned, owner-accepted and evidenced actual outcomes as distinct. Every match and write stays within authorized tenant, Book and operator scope. Verify the declared composition of these previously qualified child contracts: `checkpoint.rs`, `completion.rs`, `departure.rs`, `destination_arrival.rs`, `preparation.rs`, `progress.rs`, `stop_arrival.rs`, `stop_departure.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
accepted assignment and qualified trip observations
   ↓
Src Trips Execution interface composition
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

**Proposed; NotRun.** Planned service and partial completion. Publish one service occurrence and accept evidence for 7 of 10 requested units. Keep 3 outstanding, retain completed units through a later cancellation and leave billing, settlement and posting unknown absent their independent receipts. For this module, compare closure over `checkpoint.rs`, `completion.rs`, `departure.rs`, `destination_arrival.rs`, `preparation.rs`, `progress.rs`, `stop_arrival.rs`, `stop_departure.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.

<!-- Src Distributed Consistency interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `assignment_consistency.rs`, `custody_consistency.rs`, `distributed_verification.rs`, `partition_conflict.rs`, `reservation_consistency.rs`. The pinned owner design declares `src/distributed/consistency/mod.rs` at line 2713.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Export stable approved interfaces for `assignment_consistency.rs`, `custody_consistency.rs`, `distributed_verification.rs`, `partition_conflict.rs`, `reservation_consistency.rs`. Module registration must neither create records nor choose defaults for missing authorities. Treat requested, planned, owner-accepted and evidenced actual outcomes as distinct. Every match and write stays within authorized tenant, Book and operator scope. Verify the declared composition of these previously qualified child contracts: `assignment_consistency.rs`, `custody_consistency.rs`, `distributed_verification.rs`, `partition_conflict.rs`, `reservation_consistency.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
approved authority and storage owners
   ↓
Src Distributed Consistency interface composition
   ↓
distributed Transport writers
~~~

# Scalability

No semantic limit is imposed on valid Transport records. Page or stream at a pinned snapshot within caller policy budgets; incomplete results carry continuation or explicit coverage.

# Determinism

Pin input revisions and effective instants; order by authoritative monotonic commit order. Do not use runtime wall-clock order as a business revision. Preserve historical editions after correction.

# Resource safety

Use safe Rust and checked arithmetic. Bound temporary buffers and locks; never hold a write lock through external work. Cancel at durable boundaries, and reconcile already-dispatched requests by original scoped ID.

# Errors

Distinguish InvalidInput, ScopeDenied, StaleRevision, Conflict, Unsupported and OutcomeUnknown. Surface qualified rejections separately from absent evidence or disconnected providers; report no confirmed effect until its owner receipt is known.

# Serialization

Use versioned serialization for resource, expected revision, owner mapping and fence epoch. Carry exact quantities and explicit units, UTC instants with origin timezone where relevant, and stable IDs without lossy normalization. Preserve unknown separately from zero and absent.

# Testing

**Proposed; NotRun.** Stale writer at commit. Begin assignment in epoch 7, promote qualified writer to epoch 8 and deliver a buffered epoch 7 write. Reject stale commit without allocating anything. A current approval is bound to exact vehicle, Book and plan revision; changed input must be re-evaluated. For this module, compare closure over `assignment_consistency.rs`, `custody_consistency.rs`, `distributed_verification.rs`, `partition_conflict.rs`, `reservation_consistency.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.

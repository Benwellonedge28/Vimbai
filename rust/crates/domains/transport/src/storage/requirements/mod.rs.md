<!-- Src Storage Requirements interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `indexing.rs`, `isolation.rs`, `pagination.rs`, `retention.rs`, `transactions.rs`, `uniqueness.rs`. The pinned owner design declares `src/storage/requirements/mod.rs` at line 2862.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Export stable approved interfaces for `indexing.rs`, `isolation.rs`, `pagination.rs`, `retention.rs`, `transactions.rs`, `uniqueness.rs`. Module registration must neither create records nor choose defaults for missing authorities. Treat requested, planned, owner-accepted and evidenced actual outcomes as distinct. Every match and write stays within authorized tenant, Book and operator scope. Verify the declared composition of these previously qualified child contracts: `indexing.rs`, `isolation.rs`, `pagination.rs`, `retention.rs`, `transactions.rs`, `uniqueness.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
scoped Transport ports and observed owner receipts
   ↓
Src Storage Requirements interface composition
   ↓
Transport writer and snapshot consumers
~~~

# Scalability

No semantic limit is imposed on valid Transport records. Page or stream at a pinned snapshot within caller policy budgets; incomplete results carry continuation or explicit coverage.

# Determinism

Pin input revisions and effective instants; order by owner commit sequence and stable key. Do not use runtime wall-clock order as a business revision. Preserve historical editions after correction.

# Resource safety

Use safe Rust and checked arithmetic. Bound temporary buffers and locks; never hold a write lock through external work. Cancel at durable boundaries, and reconcile already-dispatched requests by original scoped ID.

# Errors

Distinguish InvalidInput, ScopeDenied, StaleRevision, Conflict, Unsupported and OutcomeUnknown. Surface qualified rejections separately from absent evidence or disconnected providers; report no confirmed effect until its owner receipt is known.

# Serialization

Use versioned serialization for aggregate, scope, expected revision, outcome receipt and checkpoint. Carry exact quantities and explicit units, UTC instants with origin timezone where relevant, and stable IDs without lossy normalization. Preserve unknown separately from zero and absent.

# Testing

**Proposed; NotRun.** Atomic resource write. Claim last eligible reservation twice through simultaneous writes at same revision. One reservation and one receipt persist; the loser has conflict and no event. Verify crash before commit leaves no effect and crash after commit allows original-ID resolution. For this module, compare closure over `indexing.rs`, `isolation.rs`, `pagination.rs`, `retention.rs`, `transactions.rs`, `uniqueness.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.

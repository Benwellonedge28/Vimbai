<!-- Src Telematics Processing interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `duplicate_observation.rs`, `missing_observation.rs`, `observation_validation.rs`, `operational_projection.rs`, `out_of_order_observation.rs`. The pinned owner design declares `src/telematics/processing/mod.rs` at line 1753.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Export stable approved interfaces for `duplicate_observation.rs`, `missing_observation.rs`, `observation_validation.rs`, `operational_projection.rs`, `out_of_order_observation.rs`. Module registration must neither create records nor choose defaults for missing authorities. Treat requested, planned, owner-accepted and evidenced actual outcomes as distinct. Every match and write stays within authorized tenant, Book and operator scope. Verify the declared composition of these previously qualified child contracts: `duplicate_observation.rs`, `missing_observation.rs`, `observation_validation.rs`, `operational_projection.rs`, `out_of_order_observation.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
authorized read-only civilian sensor provider
   ↓
Src Telematics Processing interface composition
   ↓
condition, usage and tracking projections
~~~

# Scalability

No semantic limit is imposed on valid Transport records. Page or stream at a pinned snapshot within caller policy budgets; incomplete results carry continuation or explicit coverage.

# Determinism

Pin input revisions and effective instants; order by scope, epoch and source sequence. Do not use runtime wall-clock order as a business revision. Preserve historical editions after correction.

# Resource safety

Use safe Rust and checked arithmetic. Bound temporary buffers and locks; never hold a write lock through external work. Cancel at durable boundaries, and reconcile already-dispatched requests by original scoped ID.

# Errors

Distinguish InvalidInput, ScopeDenied, StaleRevision, Conflict, Unsupported and OutcomeUnknown. Surface qualified rejections separately from absent evidence or disconnected providers; report no confirmed effect until its owner receipt is known.

# Serialization

Use versioned serialization for installation epoch, signal ID, observed/received time, units and quality. Carry exact quantities and explicit units, UTC instants with origin timezone where relevant, and stable IDs without lossy normalization. Preserve unknown separately from zero and absent.

# Testing

**Proposed; NotRun.** Scope and delayed readings. Deduplicate the same device sequence from the same installation epoch; reject different content on the same key. Preserve late approved history without rolling back most recent valid view. Hide precise location from unrelated Book; missing samples yield coverage gap, not zero or normal. For this module, compare closure over `duplicate_observation.rs`, `missing_observation.rs`, `observation_validation.rs`, `operational_projection.rs`, `out_of_order_observation.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.

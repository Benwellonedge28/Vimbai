<!-- Src Vehicles Composition interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `carriage_binding.rs`, `composition_validation.rs`, `trailer_binding.rs`. The pinned owner design declares `src/vehicles/composition/mod.rs` at line 696.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Export stable approved interfaces for `carriage_binding.rs`, `composition_validation.rs`, `consist_binding.rs`, `detachable_resource.rs`, `trailer_binding.rs`. Module registration must neither create records nor choose defaults for missing authorities. Treat requested, planned, owner-accepted and evidenced actual outcomes as distinct. Every match and write stays within authorized tenant, Book and operator scope. Verify the declared composition of these previously qualified child contracts: `carriage_binding.rs`, `composition_validation.rs`, `trailer_binding.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
qualified registrars, equipment and Assets owners
   ↓
Src Vehicles Composition interface composition
   ↓
fleet and dispatch readers
~~~

# Scalability

No semantic limit is imposed on valid Transport records. Page or stream at a pinned snapshot within caller policy budgets; incomplete results carry continuation or explicit coverage.

# Determinism

Pin input revisions and effective instants; order by vehicle ID and governing revision. Do not use runtime wall-clock order as a business revision. Preserve historical editions after correction.

# Resource safety

Use safe Rust and checked arithmetic. Bound temporary buffers and locks; never hold a write lock through external work. Cancel at durable boundaries, and reconcile already-dispatched requests by original scoped ID.

# Errors

Distinguish InvalidInput, ScopeDenied, StaleRevision, Conflict, Unsupported and OutcomeUnknown. Surface qualified rejections separately from absent evidence or disconnected providers; report no confirmed effect until its owner receipt is known.

# Serialization

Use versioned serialization for vehicle ID, configuration edition, authority validity and allocation state. Carry exact quantities and explicit units, UTC instants with origin timezone where relevant, and stable IDs without lossy normalization. Preserve unknown separately from zero and absent.

# Testing

**Proposed; NotRun.** Fleet allocation and asset identity. Two tenant-scoped vehicles have the same display identifier but distinct verified IDs. Reassign one under current expected revision and leave prior membership intact; second concurrent reassignment cannot overwrite the winner. A registration, asset link or accounting disposal cannot grant readiness. For this module, compare closure over `carriage_binding.rs`, `composition_validation.rs`, `trailer_binding.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.

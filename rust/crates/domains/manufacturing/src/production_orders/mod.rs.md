<!-- Src Production Orders interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `allocation.rs`, `amendments.rs`, `cancellation.rs`, `closure.rs`, `completion.rs`, `execution_reference.rs`, `history.rs`, `material_snapshot.rs`, `order.rs`, `order_line.rs`, `order_type.rs`, `release.rs`, `reopening.rs`, `routing_snapshot.rs`, `scheduling.rs`, `specification_snapshot.rs`, `suspension.rs`, `validation.rs`. The pinned owner design declares `src/production_orders/mod.rs` at line 987.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Export stable approved interfaces for `allocation.rs`, `amendments.rs`, `cancellation.rs`, `closure.rs`, `completion.rs`, `execution_reference.rs`, `history.rs`, `material_snapshot.rs`, `order.rs`, `order_line.rs`, `order_type.rs`, `release.rs`, `reopening.rs`, `requirements.rs`, `routing_snapshot.rs`, `scheduling.rs`, `specification_snapshot.rs`, `suspension.rs`, `validation.rs`. Module registration must neither create records nor choose defaults for missing authorities. Treat requested, planned, owner-accepted and evidenced actual outcomes as distinct. This contract is administrative software for ordinary civilian goods; no procedures, setpoints, process formulas, tool designs or device actuation are in scope. Every match and write stays within authorized tenant, Book and site scope. Verify the declared composition of these previously qualified child contracts: `allocation.rs`, `amendments.rs`, `cancellation.rs`, `closure.rs`, `completion.rs`, `execution_reference.rs`, `history.rs`, `material_snapshot.rs`, `order.rs`, `order_line.rs`, `order_type.rs`, `release.rs`, `reopening.rs`, `routing_snapshot.rs`, `scheduling.rs`, `specification_snapshot.rs`, `suspension.rs`, `validation.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
authorized plan and ordinary product/quantity owners
   ↓
Src Production Orders interface composition
   ↓
work order planning and proof readers
~~~

# Scalability

No semantic limit is imposed on valid Manufacturing records. Page or stream at a pinned snapshot within caller policy budgets; incomplete results carry continuation or explicit coverage.

# Determinism

Pin input revisions and effective instants; order by scope, order version and deterministic line order. Do not use runtime wall-clock order as a business revision. Preserve historical editions after correction.

# Resource safety

Use safe Rust and checked arithmetic. Bound temporary buffers and locks; never hold a write lock through external work. Cancel at durable boundaries, and reconcile already-dispatched requests by original scoped ID.

# Errors

Distinguish InvalidInput, ScopeDenied, StaleRevision, Conflict, Unsupported and OutcomeUnknown. Surface qualified rejections separately from absent evidence or disconnected providers; report no confirmed effect until its owner receipt is known.

# Serialization

Use versioned serialization for approved order and line, exact quantities, source version and status. Carry exact quantities and explicit units, UTC instants with origin timezone where relevant, and stable IDs without lossy normalization. Preserve unknown separately from zero and absent.

# Testing

**Proposed; NotRun.** Partial work order completion. Order ten ordinary units and qualify completion evidence for eight. Of those, seven qualify for release and one on hold. Keep two outstanding; no Inventory receipt status unless independently issued. For this module, compare closure over `allocation.rs`, `amendments.rs`, `cancellation.rs`, `closure.rs`, `completion.rs`, `execution_reference.rs`, `history.rs`, `material_snapshot.rs`, `order.rs`, `order_line.rs`, `order_type.rs`, `release.rs`, `reopening.rs`, `routing_snapshot.rs`, `scheduling.rs`, `specification_snapshot.rs`, `suspension.rs`, `validation.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.

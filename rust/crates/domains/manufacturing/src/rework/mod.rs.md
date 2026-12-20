<!-- Src Rework interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `acceptance.rs`, `closure.rs`, `inspection.rs`, `rejection.rs`, `rework_request.rs`, `rework_routing.rs`. The pinned owner design declares `src/rework/mod.rs` at line 1428.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Export stable approved interfaces for `acceptance.rs`, `closure.rs`, `cost_reference.rs`, `eligibility.rs`, `execution.rs`, `inspection.rs`, `material_requirements.rs`, `rejection.rs`, `rework_order.rs`, `rework_request.rs`, `rework_routing.rs`. Module registration must neither create records nor choose defaults for missing authorities. Treat requested, planned, owner-accepted and evidenced actual outcomes as distinct. This contract is administrative software for ordinary civilian goods; no procedures, setpoints, process formulas, tool designs or device actuation are in scope. Every match and write stays within authorized tenant, Book and site scope. Verify the declared composition of these previously qualified child contracts: `acceptance.rs`, `closure.rs`, `inspection.rs`, `rejection.rs`, `rework_request.rs`, `rework_routing.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
competent civilian supervisors and qualified relevant receipts
   ↓
Src Rework interface composition
   ↓
work records and review
~~~

# Scalability

No semantic limit is imposed on valid Manufacturing records. Page or stream at a pinned snapshot within caller policy budgets; incomplete results carry continuation or explicit coverage.

# Determinism

Pin input revisions and effective instants; order by lot and qualified decision revision. Do not use runtime wall-clock order as a business revision. Preserve historical editions after correction.

# Resource safety

Use safe Rust and checked arithmetic. Bound temporary buffers and locks; never hold a write lock through external work. Cancel at durable boundaries, and reconcile already-dispatched requests by original scoped ID.

# Errors

Distinguish InvalidInput, ScopeDenied, StaleRevision, Conflict, Unsupported and OutcomeUnknown. Surface qualified rejections separately from absent evidence or disconnected providers; report no confirmed effect until its owner receipt is known.

# Serialization

Use versioned serialization for lot, accepted administrative rework scope and evidence status. Carry exact quantities and explicit units, UTC instants with origin timezone where relevant, and stable IDs without lossy normalization. Preserve unknown separately from zero and absent.

# Testing

**Proposed; NotRun.** Administrative rework does not release. Two held ordinary units have accepted administrative rework evidence. Without separately qualified quality disposition and competent release they stay held, and no physical procedure or automatic stock status is generated. For this module, compare closure over `acceptance.rs`, `closure.rs`, `inspection.rs`, `rejection.rs`, `rework_request.rs`, `rework_routing.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.

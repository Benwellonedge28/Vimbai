<!-- Src Work Orders interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `assignment.rs`, `completion.rs`, `dependencies.rs`, `dispatch.rs`, `exception.rs`, `handover.rs`, `operation.rs`, `pause.rs`, `resume.rs`, `start.rs`, `task.rs`, `validation.rs`, `work_order.rs`. The pinned owner design declares `src/work_orders/mod.rs` at line 1053.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Export stable approved interfaces for `assignment.rs`, `completion.rs`, `dependencies.rs`, `dispatch.rs`, `exception.rs`, `handover.rs`, `instructions.rs`, `operation.rs`, `pause.rs`, `resume.rs`, `setup.rs`, `start.rs`, `task.rs`, `validation.rs`, `work_order.rs`. Module registration must neither create records nor choose defaults for missing authorities. Treat requested, planned, owner-accepted and evidenced actual outcomes as distinct. This contract is administrative software for ordinary civilian goods; no procedures, setpoints, process formulas, tool designs or device actuation are in scope. Every match and write stays within authorized tenant, Book and site scope. Verify the declared composition of these previously qualified child contracts: `assignment.rs`, `completion.rs`, `dependencies.rs`, `dispatch.rs`, `exception.rs`, `handover.rs`, `operation.rs`, `pause.rs`, `resume.rs`, `start.rs`, `task.rs`, `validation.rs`, `work_order.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
approved civilian work order owner and qualified operational observations
   ↓
Src Work Orders interface composition
   ↓
work status and accepted output readers
~~~

# Scalability

No semantic limit is imposed on valid Manufacturing records. Page or stream at a pinned snapshot within caller policy budgets; incomplete results carry continuation or explicit coverage.

# Determinism

Pin input revisions and effective instants; order by work order and immutable source revision. Do not use runtime wall-clock order as a business revision. Preserve historical editions after correction.

# Resource safety

Use safe Rust and checked arithmetic. Bound temporary buffers and locks; never hold a write lock through external work. Cancel at durable boundaries, and reconcile already-dispatched requests by original scoped ID.

# Errors

Distinguish InvalidInput, ScopeDenied, StaleRevision, Conflict, Unsupported and OutcomeUnknown. Surface qualified rejections separately from absent evidence or disconnected providers; report no confirmed effect until its owner receipt is known.

# Serialization

Use versioned serialization for job/task scope, qualified schedule, receipts and statuses. Carry exact quantities and explicit units, UTC instants with origin timezone where relevant, and stable IDs without lossy normalization. Preserve unknown separately from zero and absent.

# Testing

**Proposed; NotRun.** Partial work order completion. Order ten ordinary units and qualify completion evidence for eight. Of those, seven qualify for release and one on hold. Keep two outstanding; no Inventory receipt status unless independently issued. For this module, compare closure over `assignment.rs`, `completion.rs`, `dependencies.rs`, `dispatch.rs`, `exception.rs`, `handover.rs`, `operation.rs`, `pause.rs`, `resume.rs`, `start.rs`, `task.rs`, `validation.rs`, `work_order.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.

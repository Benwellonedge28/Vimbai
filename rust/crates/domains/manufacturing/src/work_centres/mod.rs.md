<!-- Src Work Centres interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `assignment.rs`, `availability.rs`, `capability.rs`, `efficiency.rs`, `labour_group.rs`, `machine_group.rs`, `restrictions.rs`, `setup_matrix.rs`, `validation.rs`, `work_centre.rs`. The pinned owner design declares `src/work_centres/mod.rs` at line 751.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Export stable approved interfaces for `assignment.rs`, `availability.rs`, `capability.rs`, `changeover.rs`, `efficiency.rs`, `labour_group.rs`, `machine_group.rs`, `restrictions.rs`, `setup_matrix.rs`, `validation.rs`, `work_centre.rs`. Module registration must neither create records nor choose defaults for missing authorities. Treat requested, planned, owner-accepted and evidenced actual outcomes as distinct. This contract is administrative software for ordinary civilian goods; no procedures, setpoints, process formulas, tool designs or device actuation are in scope. Every match and write stays within authorized tenant, Book and site scope. Verify the declared composition of these previously qualified child contracts: `assignment.rs`, `availability.rs`, `capability.rs`, `efficiency.rs`, `labour_group.rs`, `machine_group.rs`, `restrictions.rs`, `setup_matrix.rs`, `validation.rs`, `work_centre.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
qualified civilian equipment and staffing references
   ↓
Src Work Centres interface composition
   ↓
scheduling and capacity readers
~~~

# Scalability

No semantic limit is imposed on valid Manufacturing records. Page or stream at a pinned snapshot within caller policy budgets; incomplete results carry continuation or explicit coverage.

# Determinism

Pin input revisions and effective instants; order by centre, window and authority edition. Do not use runtime wall-clock order as a business revision. Preserve historical editions after correction.

# Resource safety

Use safe Rust and checked arithmetic. Bound temporary buffers and locks; never hold a write lock through external work. Cancel at durable boundaries, and reconcile already-dispatched requests by original scoped ID.

# Errors

Distinguish InvalidInput, ScopeDenied, StaleRevision, Conflict, Unsupported and OutcomeUnknown. Surface qualified rejections separately from absent evidence or disconnected providers; report no confirmed effect until its owner receipt is known.

# Serialization

Use versioned serialization for centre ID, capability/restriction refs, window and accepted disposition. Carry exact quantities and explicit units, UTC instants with origin timezone where relevant, and stable IDs without lossy normalization. Preserve unknown separately from zero and absent.

# Testing

**Proposed; NotRun.** Capacity and schedule. Two ordinary work requests compete for one approved resource in [08:00,09:00). Only one qualifies for committed reservation; adjacent [09:00,10:00) need not conflict. Stale/unavailable authority leaves candidate unresolved; publishing a schedule does not control equipment. For this module, compare closure over `assignment.rs`, `availability.rs`, `capability.rs`, `efficiency.rs`, `labour_group.rs`, `machine_group.rs`, `restrictions.rs`, `setup_matrix.rs`, `validation.rs`, `work_centre.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.

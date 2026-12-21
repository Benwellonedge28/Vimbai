<!-- Src Planning Material Requirements interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `lead_times.rs`, `lot_sizing.rs`, `pegging.rs`, `planned_receipts.rs`, `planned_releases.rs`, `shortage.rs`. The pinned owner design declares `src/planning/material_requirements/mod.rs` at line 855.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Export stable approved interfaces for `gross_requirements.rs`, `lead_times.rs`, `lot_sizing.rs`, `net_requirements.rs`, `pegging.rs`, `planned_receipts.rs`, `planned_releases.rs`, `safety_stock_reference.rs`, `shortage.rs`. Module registration must neither create records nor choose defaults for missing authorities. Treat requested, planned, owner-accepted and evidenced actual outcomes as distinct. This contract is administrative software for ordinary civilian goods; no procedures, setpoints, process formulas, tool designs or device actuation are in scope. Every match and write stays within authorized tenant, Book and site scope. Verify the declared composition of these previously qualified child contracts: `lead_times.rs`, `lot_sizing.rs`, `pegging.rs`, `planned_receipts.rs`, `planned_releases.rs`, `shortage.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
approved capacity, ordinary goods demand and independent restrictions
   ↓
Src Planning Material Requirements interface composition
   ↓
ordinary scheduling and plan publication
~~~

# Scalability

No semantic limit is imposed on valid Manufacturing records. Page or stream at a pinned snapshot within caller policy budgets; incomplete results carry continuation or explicit coverage.

# Determinism

Pin input revisions and effective instants; order by plan edition, bucket and stable candidate order. Do not use runtime wall-clock order as a business revision. Preserve historical editions after correction.

# Resource safety

Use safe Rust and checked arithmetic. Bound temporary buffers and locks; never hold a write lock through external work. Cancel at durable boundaries, and reconcile already-dispatched requests by original scoped ID.

# Errors

Distinguish InvalidInput, ScopeDenied, StaleRevision, Conflict, Unsupported and OutcomeUnknown. Surface qualified rejections separately from absent evidence or disconnected providers; report no confirmed effect until its owner receipt is known.

# Serialization

Use versioned serialization for horizon and as-of, plan revision, constraints and feasibility. Carry exact quantities and explicit units, UTC instants with origin timezone where relevant, and stable IDs without lossy normalization. Preserve unknown separately from zero and absent.

# Testing

**Proposed; NotRun.** Capacity and schedule. Two ordinary work requests compete for one approved resource in [08:00,09:00). Only one qualifies for committed reservation; adjacent [09:00,10:00) need not conflict. Stale/unavailable authority leaves candidate unresolved; publishing a schedule does not control equipment. For this module, compare closure over `lead_times.rs`, `lot_sizing.rs`, `pegging.rs`, `planned_receipts.rs`, `planned_releases.rs`, `shortage.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.

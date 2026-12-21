<!-- Src Policies interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `approval_policy.rs`, `completion_policy.rs`, `effective_policy.rs`, `exception_policy.rs`, `material_policy.rs`, `offline_policy.rs`, `planning_policy.rs`, `production_policy.rs`, `quality_policy.rs`, `release_policy.rs`, `rework_policy.rs`, `scheduling_policy.rs`, `subcontracting_policy.rs`, `substitution_policy.rs`, `validation.rs`, `waste_policy.rs`, `yield_policy.rs`. The pinned owner design declares `src/policies/mod.rs` at line 461.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Export stable approved interfaces for `approval_policy.rs`, `completion_policy.rs`, `effective_policy.rs`, `exception_policy.rs`, `material_policy.rs`, `offline_policy.rs`, `planning_policy.rs`, `production_policy.rs`, `quality_policy.rs`, `release_policy.rs`, `rework_policy.rs`, `scheduling_policy.rs`, `subcontracting_policy.rs`, `substitution_policy.rs`, `validation.rs`, `waste_policy.rs`, `yield_policy.rs`. Module registration must neither create records nor choose defaults for missing authorities. Treat requested, planned, owner-accepted and evidenced actual outcomes as distinct. This contract is administrative software for ordinary civilian goods; no procedures, setpoints, process formulas, tool designs or device actuation are in scope. Every match and write stays within authorized tenant, Book and site scope. Verify the declared composition of these previously qualified child contracts: `approval_policy.rs`, `completion_policy.rs`, `effective_policy.rs`, `exception_policy.rs`, `material_policy.rs`, `offline_policy.rs`, `planning_policy.rs`, `production_policy.rs`, `quality_policy.rs`, `release_policy.rs`, `rework_policy.rs`, `scheduling_policy.rs`, `subcontracting_policy.rs`, `substitution_policy.rs`, `validation.rs`, `waste_policy.rs`, `yield_policy.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
qualified governing owner requirements
   ↓
Src Policies interface composition
   ↓
Manufacturing record transition guards
~~~

# Scalability

No semantic limit is imposed on valid Manufacturing records. Page or stream at a pinned snapshot within caller policy budgets; incomplete results carry continuation or explicit coverage.

# Determinism

Pin input revisions and effective instants; order by effective window and qualified evidence edition. Do not use runtime wall-clock order as a business revision. Preserve historical editions after correction.

# Resource safety

Use safe Rust and checked arithmetic. Bound temporary buffers and locks; never hold a write lock through external work. Cancel at durable boundaries, and reconcile already-dispatched requests by original scoped ID.

# Errors

Distinguish InvalidInput, ScopeDenied, StaleRevision, Conflict, Unsupported and OutcomeUnknown. Surface qualified rejections separately from absent evidence or disconnected providers; report no confirmed effect until its owner receipt is known.

# Serialization

Use versioned serialization for policy edition, authority, dates and eligibility state. Carry exact quantities and explicit units, UTC instants with origin timezone where relevant, and stable IDs without lossy normalization. Preserve unknown separately from zero and absent.

# Testing

**Proposed; NotRun.** Current independent qualification. Given expired qualification, valid prior revision and a separate current incompatible scope, reject qualified scheduling/release. After a matching current disposition only its approved administrative scope advances. No physical action or settings follow. For this module, compare closure over `approval_policy.rs`, `completion_policy.rs`, `effective_policy.rs`, `exception_policy.rs`, `material_policy.rs`, `offline_policy.rs`, `planning_policy.rs`, `production_policy.rs`, `quality_policy.rs`, `release_policy.rs`, `rework_policy.rs`, `scheduling_policy.rs`, `subcontracting_policy.rs`, `substitution_policy.rs`, `validation.rs`, `waste_policy.rs`, `yield_policy.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.

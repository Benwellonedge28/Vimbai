<!-- Src Personnel Duties interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `duty_assignment.rs`, `duty_break.rs`, `duty_compliance.rs`, `duty_conflict.rs`, `duty_end.rs`, `duty_handover.rs`, `duty_period.rs`, `duty_start.rs`, `rest_requirement.rs`, `working_time_binding.rs`. The pinned owner design declares `src/personnel/duties/mod.rs` at line 1557.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Export stable approved interfaces for `duty_assignment.rs`, `duty_break.rs`, `duty_compliance.rs`, `duty_conflict.rs`, `duty_end.rs`, `duty_handover.rs`, `duty_period.rs`, `duty_start.rs`, `fatigue_risk_binding.rs`, `rest_requirement.rs`, `working_time_binding.rs`. Module registration must neither create records nor choose defaults for missing authorities. Treat requested, planned, owner-accepted and evidenced actual outcomes as distinct. Every match and write stays within authorized tenant, Book and operator scope. Verify the declared composition of these previously qualified child contracts: `duty_assignment.rs`, `duty_break.rs`, `duty_compliance.rs`, `duty_conflict.rs`, `duty_end.rs`, `duty_handover.rs`, `duty_period.rs`, `duty_start.rs`, `rest_requirement.rs`, `working_time_binding.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
authorized operator and qualification owners
   ↓
Src Personnel Duties interface composition
   ↓
dispatcher and restricted duty readers
~~~

# Scalability

No semantic limit is imposed on valid Transport records. Page or stream at a pinned snapshot within caller policy budgets; incomplete results carry continuation or explicit coverage.

# Determinism

Pin input revisions and effective instants; order by worker handle, duty start and accepted revision. Do not use runtime wall-clock order as a business revision. Preserve historical editions after correction.

# Resource safety

Use safe Rust and checked arithmetic. Bound temporary buffers and locks; never hold a write lock through external work. Cancel at durable boundaries, and reconcile already-dispatched requests by original scoped ID.

# Errors

Distinguish InvalidInput, ScopeDenied, StaleRevision, Conflict, Unsupported and OutcomeUnknown. Surface qualified rejections separately from absent evidence or disconnected providers; report no confirmed effect until its owner receipt is known.

# Serialization

Use versioned serialization for opaque worker handle, role, effective time and qualification edition. Carry exact quantities and explicit units, UTC instants with origin timezone where relevant, and stable IDs without lossy normalization. Preserve unknown separately from zero and absent.

# Testing

**Proposed; NotRun.** Duty conflict and qualification expiry. Person A is assigned [08:00,10:00) with qualification expiring 10:00; reject a concurrent [09:00,11:00) claim and [10:00,11:00) without an independent renewal. An unrecorded break cannot improve compliance status; approved time corrections never rewrite payroll. For this module, compare closure over `duty_assignment.rs`, `duty_break.rs`, `duty_compliance.rs`, `duty_conflict.rs`, `duty_end.rs`, `duty_handover.rs`, `duty_period.rs`, `duty_start.rs`, `rest_requirement.rs`, `working_time_binding.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.

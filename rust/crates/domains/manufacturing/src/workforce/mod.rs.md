<!-- Src Workforce interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `certification_evidence.rs`, `competency_evidence.rs`, `idle_time.rs`, `labour_confirmation.rs`, `labour_cost_reference.rs`, `operation_assignment.rs`, `overtime_evidence.rs`, `productive_time.rs`, `shift_assignment.rs`, `team_reference.rs`, `validation.rs`, `worker_reference.rs`. The pinned owner design declares `src/workforce/mod.rs` at line 1516.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Export stable approved interfaces for `certification_evidence.rs`, `competency_evidence.rs`, `idle_time.rs`, `labour_confirmation.rs`, `labour_cost_reference.rs`, `operation_assignment.rs`, `overtime_evidence.rs`, `productive_time.rs`, `shift_assignment.rs`, `team_reference.rs`, `validation.rs`, `worker_reference.rs`. Module registration must neither create records nor choose defaults for missing authorities. Treat requested, planned, owner-accepted and evidenced actual outcomes as distinct. This contract is administrative software for ordinary civilian goods; no procedures, setpoints, process formulas, tool designs or device actuation are in scope. Every match and write stays within authorized tenant, Book and site scope. Verify the declared composition of these previously qualified child contracts: `certification_evidence.rs`, `competency_evidence.rs`, `idle_time.rs`, `labour_confirmation.rs`, `labour_cost_reference.rs`, `operation_assignment.rs`, `overtime_evidence.rs`, `productive_time.rs`, `shift_assignment.rs`, `team_reference.rs`, `validation.rs`, `worker_reference.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
authorized civilian workforce owner and approved time evidence
   ↓
Src Workforce interface composition
   ↓
qualified manufacturing scheduling and Payroll inputs
~~~

# Scalability

No semantic limit is imposed on valid Manufacturing records. Page or stream at a pinned snapshot within caller policy budgets; incomplete results carry continuation or explicit coverage.

# Determinism

Pin input revisions and effective instants; order by worker scope and approved occurrence revision. Do not use runtime wall-clock order as a business revision. Preserve historical editions after correction.

# Resource safety

Use safe Rust and checked arithmetic. Bound temporary buffers and locks; never hold a write lock through external work. Cancel at durable boundaries, and reconcile already-dispatched requests by original scoped ID.

# Errors

Distinguish InvalidInput, ScopeDenied, StaleRevision, Conflict, Unsupported and OutcomeUnknown. Surface qualified rejections separately from absent evidence or disconnected providers; report no confirmed effect until its owner receipt is known.

# Serialization

Use versioned serialization for opaque actor ID, exact time, scope and qualification status. Carry exact quantities and explicit units, UTC instants with origin timezone where relevant, and stable IDs without lossy normalization. Preserve unknown separately from zero and absent.

# Testing

**Proposed; NotRun.** Work time and employment authority. Given an approved six-hour time record and a later accepted correction to seven, preserve both editions. Export only qualified time/cost references for Payroll; do not derive wages or mutate approved payroll run. Competency state and scheduled roster remain separate. For this module, compare closure over `certification_evidence.rs`, `competency_evidence.rs`, `idle_time.rs`, `labour_confirmation.rs`, `labour_cost_reference.rs`, `operation_assignment.rs`, `overtime_evidence.rs`, `productive_time.rs`, `shift_assignment.rs`, `team_reference.rs`, `validation.rs`, `worker_reference.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.

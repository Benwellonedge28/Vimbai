<!-- Src Branches interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `branch_book_reference.rs`, `branch_department_assignment.rs`, `branch_management_reference.rs`, `branch_profile.rs`, `branch_reference.rs`, `branch_responsibility.rs`, `geographic_reference.rs`, `operating_scope.rs`, `verification.rs`. The pinned owner design declares `src/branches/mod.rs` at line 1107.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Export stable approved interfaces for `branch_book_reference.rs`, `branch_department_assignment.rs`, `branch_management_reference.rs`, `branch_profile.rs`, `branch_reference.rs`, `branch_responsibility.rs`, `geographic_reference.rs`, `operating_scope.rs`, `verification.rs`. Module registration must neither create records nor choose defaults for missing authorities. Treat requested, planned, owner-accepted and evidenced actual outcomes as distinct. Authority assigned for one purpose, action and effective version cannot confer unrelated rights. Every match and write stays within authorized tenant, Book and organizational scope. Verify the declared composition of these previously qualified child contracts: `branch_book_reference.rs`, `branch_department_assignment.rs`, `branch_management_reference.rs`, `branch_profile.rs`, `branch_reference.rs`, `branch_responsibility.rs`, `geographic_reference.rs`, `operating_scope.rs`, `verification.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
approved hierarchy plus qualified branch/Book refs
   ↓
Src Branches interface composition
   ↓
branch scope and structure readers
~~~

# Scalability

No semantic limit is imposed on valid Departmental records. Page or stream at a pinned snapshot within caller policy budgets; incomplete results carry continuation or explicit coverage.

# Determinism

Pin input revisions and effective instants; order by scope and qualified branch edition. Do not use runtime wall-clock order as a business revision. Preserve historical editions after correction.

# Resource safety

Use safe Rust and checked arithmetic. Bound temporary buffers and locks; never hold a write lock through external work. Cancel at durable boundaries, and reconcile already-dispatched requests by original scoped ID.

# Errors

Distinguish InvalidInput, ScopeDenied, StaleRevision, Conflict, Unsupported and OutcomeUnknown. Surface qualified rejections separately from absent evidence or disconnected providers; report no confirmed effect until its owner receipt is known.

# Serialization

Use versioned serialization for branch, department, scope and effective dates. Carry exact quantities and explicit units, UTC instants with origin timezone where relevant, and stable IDs without lossy normalization. Preserve unknown separately from zero and absent.

# Testing

**Proposed; NotRun.** Matrix reporting versus hierarchy. Functional oversight links two departments while their operational containment stays acyclic. Reject proposed structural cycle, allow a separately qualified cross-functional relation without new grants, and keep previous reporting snapshot after reparenting. For this module, compare closure over `branch_book_reference.rs`, `branch_department_assignment.rs`, `branch_management_reference.rs`, `branch_profile.rs`, `branch_reference.rs`, `branch_responsibility.rs`, `geographic_reference.rs`, `operating_scope.rs`, `verification.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.

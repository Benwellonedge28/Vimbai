<!-- Src Approvals interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `approval_evidence.rs`, `cancellation_approval.rs`, `deviation_approval.rs`, `engineering_approval.rs`, `material_substitution.rs`, `order_release.rs`, `plan_approval.rs`, `quality_release.rs`, `rework_approval.rs`, `validation.rs`. The pinned owner design declares `src/approvals/mod.rs` at line 1968.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Export stable approved interfaces for `approval_evidence.rs`, `cancellation_approval.rs`, `deviation_approval.rs`, `engineering_approval.rs`, `material_substitution.rs`, `order_release.rs`, `plan_approval.rs`, `quality_release.rs`, `rework_approval.rs`, `validation.rs`. Module registration must neither create records nor choose defaults for missing authorities. Treat requested, planned, owner-accepted and evidenced actual outcomes as distinct. This contract is administrative software for ordinary civilian goods; no procedures, setpoints, process formulas, tool designs or device actuation are in scope. Every match and write stays within authorized tenant, Book and site scope. Verify the declared composition of these previously qualified child contracts: `approval_evidence.rs`, `cancellation_approval.rs`, `deviation_approval.rs`, `engineering_approval.rs`, `material_substitution.rs`, `order_release.rs`, `plan_approval.rs`, `quality_release.rs`, `rework_approval.rs`, `validation.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
competent review and workflow/security owners
   ↓
Src Approvals interface composition
   ↓
scope and write guards
~~~

# Scalability

No semantic limit is imposed on valid Manufacturing records. Page or stream at a pinned snapshot within caller policy budgets; incomplete results carry continuation or explicit coverage.

# Determinism

Pin input revisions and effective instants; order by operation and qualified decision edition. Do not use runtime wall-clock order as a business revision. Preserve historical editions after correction.

# Resource safety

Use safe Rust and checked arithmetic. Bound temporary buffers and locks; never hold a write lock through external work. Cancel at durable boundaries, and reconcile already-dispatched requests by original scoped ID.

# Errors

Distinguish InvalidInput, ScopeDenied, StaleRevision, Conflict, Unsupported and OutcomeUnknown. Surface qualified rejections separately from absent evidence or disconnected providers; report no confirmed effect until its owner receipt is known.

# Serialization

Use versioned serialization for action, approval kind, frozen inputs and expiry. Carry exact quantities and explicit units, UTC instants with origin timezone where relevant, and stable IDs without lossy normalization. Preserve unknown separately from zero and absent.

# Testing

**Proposed; NotRun.** Scope and current approval. Plan an ordinary civilian household goods job under explicitly granted Book and site. After approval for V1 change scope to V2 and attempt release using V1; deny without starting work, stock effects or reviving revoked rights. Exercise Personal, Household, Community, Hustle, Sole Trader and Company through same explicit authorities. For this module, compare closure over `approval_evidence.rs`, `cancellation_approval.rs`, `deviation_approval.rs`, `engineering_approval.rs`, `material_substitution.rs`, `order_release.rs`, `plan_approval.rs`, `quality_release.rs`, `rework_approval.rs`, `validation.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.

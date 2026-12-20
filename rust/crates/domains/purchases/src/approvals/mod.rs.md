<!-- Src Approvals interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `adjustment_approval.rs`, `approval_evidence.rs`, `approval_requirement.rs`, `approval_revision.rs`, `cancellation_approval.rs`, `invoice_approval.rs`, `matching_exception_approval.rs`, `purchase_approval.rs`, `return_approval.rs`, `validation.rs`. The pinned owner design declares `src/approvals/mod.rs` at line 2016.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Export stable approved interfaces for `adjustment_approval.rs`, `approval_evidence.rs`, `approval_requirement.rs`, `approval_revision.rs`, `cancellation_approval.rs`, `invoice_approval.rs`, `matching_exception_approval.rs`, `purchase_approval.rs`, `return_approval.rs`, `validation.rs`. Module registration must neither create records nor choose defaults for missing authorities. Treat requested, planned, owner-accepted and evidenced actual outcomes as distinct. Every match and write stays within authorized tenant, Book and operator scope. Verify the declared composition of these previously qualified child contracts: `adjustment_approval.rs`, `approval_evidence.rs`, `approval_requirement.rs`, `approval_revision.rs`, `cancellation_approval.rs`, `invoice_approval.rs`, `matching_exception_approval.rs`, `purchase_approval.rs`, `return_approval.rs`, `validation.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
qualified independent approver and governing policy
   ↓
Src Approvals interface composition
   ↓
purchase/return/match transition guards
~~~

# Scalability

No semantic limit is imposed on valid Purchases records. Page or stream at a pinned snapshot within caller policy budgets; incomplete results carry continuation or explicit coverage.

# Determinism

Pin input revisions and effective instants; order by original action and exact decision edition. Do not use runtime wall-clock order as a business revision. Preserve historical editions after correction.

# Resource safety

Use safe Rust and checked arithmetic. Bound temporary buffers and locks; never hold a write lock through external work. Cancel at durable boundaries, and reconcile already-dispatched requests by original scoped ID.

# Errors

Distinguish InvalidInput, ScopeDenied, StaleRevision, Conflict, Unsupported and OutcomeUnknown. Surface qualified rejections separately from absent evidence or disconnected providers; report no confirmed effect until its owner receipt is known.

# Serialization

Use versioned serialization for actor, action, accepted revision, authorized bounds and decision. Carry exact quantities and explicit units, UTC instants with origin timezone where relevant, and stable IDs without lossy normalization. Preserve unknown separately from zero and absent.

# Testing

**Proposed; NotRun.** Approval tied to exact revision. Approve PO for 12 units at USD 2.50. Change supplier or price on revision V2 and replay V1 approval. Refuse the stale approval and do not reserve, receive, match or post. New scoped approval qualifies only after proper owner checks. For this module, compare closure over `adjustment_approval.rs`, `approval_evidence.rs`, `approval_requirement.rs`, `approval_revision.rs`, `cancellation_approval.rs`, `invoice_approval.rs`, `matching_exception_approval.rs`, `purchase_approval.rs`, `return_approval.rs`, `validation.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.

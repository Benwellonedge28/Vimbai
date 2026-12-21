<!-- Src Approvals interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `amendment_approval.rs`, `approval_evidence.rs`, `approval_reference.rs`, `approval_request.rs`, `approval_requirement.rs`, `approval_scope.rs`, `cancellation_approval.rs`, `commercial_exception_approval.rs`, `credit_exception_reference.rs`, `invalidation.rs`, `order_approval.rs`, `price_override_approval.rs`, `quotation_approval.rs`, `return_approval.rs`. The pinned owner design declares `src/approvals/mod.rs` at line 1898.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Export stable approved interfaces for `amendment_approval.rs`, `approval_evidence.rs`, `approval_reference.rs`, `approval_request.rs`, `approval_requirement.rs`, `approval_scope.rs`, `cancellation_approval.rs`, `commercial_exception_approval.rs`, `credit_exception_reference.rs`, `invalidation.rs`, `order_approval.rs`, `price_override_approval.rs`, `quotation_approval.rs`, `return_approval.rs`. Module registration must neither create records nor choose defaults for missing authorities. Treat requested, planned, owner-accepted and evidenced actual outcomes as distinct. Every match and write stays within authorized tenant, Book and operator scope. Verify the declared composition of these previously qualified child contracts: `amendment_approval.rs`, `approval_evidence.rs`, `approval_reference.rs`, `approval_request.rs`, `approval_requirement.rs`, `approval_scope.rs`, `cancellation_approval.rs`, `commercial_exception_approval.rs`, `credit_exception_reference.rs`, `invalidation.rs`, `order_approval.rs`, `price_override_approval.rs`, `quotation_approval.rs`, `return_approval.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
authorized request and workflow/security owners
   ↓
Src Approvals interface composition
   ↓
sales transition guards
~~~

# Scalability

No semantic limit is imposed on valid Sales records. Page or stream at a pinned snapshot within caller policy budgets; incomplete results carry continuation or explicit coverage.

# Determinism

Pin input revisions and effective instants; order by operation ID and decision revision. Do not use runtime wall-clock order as a business revision. Preserve historical editions after correction.

# Resource safety

Use safe Rust and checked arithmetic. Bound temporary buffers and locks; never hold a write lock through external work. Cancel at durable boundaries, and reconcile already-dispatched requests by original scoped ID.

# Errors

Distinguish InvalidInput, ScopeDenied, StaleRevision, Conflict, Unsupported and OutcomeUnknown. Surface qualified rejections separately from absent evidence or disconnected providers; report no confirmed effect until its owner receipt is known.

# Serialization

Use versioned serialization for action, expected revision, policy edition, authority and result. Carry exact quantities and explicit units, UTC instants with origin timezone where relevant, and stable IDs without lossy normalization. Preserve unknown separately from zero and absent.

# Testing

**Proposed; NotRun.** Stale approval. Approve an order at quantity four with frozen revision. Change quantity to five then attempt application with original approval; reject without updates. Fresh scoped approval allows single application using expected revision. For this module, compare closure over `amendment_approval.rs`, `approval_evidence.rs`, `approval_reference.rs`, `approval_request.rs`, `approval_requirement.rs`, `approval_scope.rs`, `cancellation_approval.rs`, `commercial_exception_approval.rs`, `credit_exception_reference.rs`, `invalidation.rs`, `order_approval.rs`, `price_override_approval.rs`, `quotation_approval.rs`, `return_approval.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.

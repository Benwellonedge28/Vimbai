<!-- Src Advances interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `advance_application_request.rs`, `advance_reference.rs`, `advance_refund_reference.rs`, `advance_requirement.rs`, `advance_settlement_evidence.rs`, `reconciliation.rs`, `unapplied_advance_reference.rs`. The pinned owner design declares `src/advances/mod.rs` at line 1468.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Export stable approved interfaces for `advance_application_request.rs`, `advance_reference.rs`, `advance_refund_reference.rs`, `advance_requirement.rs`, `advance_settlement_evidence.rs`, `reconciliation.rs`, `unapplied_advance_reference.rs`. Module registration must neither create records nor choose defaults for missing authorities. Treat requested, planned, owner-accepted and evidenced actual outcomes as distinct. Every match and write stays within authorized tenant, Book and operator scope. Verify the declared composition of these previously qualified child contracts: `advance_application_request.rs`, `advance_reference.rs`, `advance_refund_reference.rs`, `advance_requirement.rs`, `advance_settlement_evidence.rs`, `reconciliation.rs`, `unapplied_advance_reference.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
authorized advances, bank observation and qualified application
   ↓
Src Advances interface composition
   ↓
Purchases advance review
~~~

# Scalability

No semantic limit is imposed on valid Purchases records. Page or stream at a pinned snapshot within caller policy budgets; incomplete results carry continuation or explicit coverage.

# Determinism

Pin input revisions and effective instants; order by advance and accepted application sequence. Do not use runtime wall-clock order as a business revision. Preserve historical editions after correction.

# Resource safety

Use safe Rust and checked arithmetic. Bound temporary buffers and locks; never hold a write lock through external work. Cancel at durable boundaries, and reconcile already-dispatched requests by original scoped ID.

# Errors

Distinguish InvalidInput, ScopeDenied, StaleRevision, Conflict, Unsupported and OutcomeUnknown. Surface qualified rejections separately from absent evidence or disconnected providers; report no confirmed effect until its owner receipt is known.

# Serialization

Use versioned serialization for advance ID, exact currency and transferred/applied/refunded scopes. Carry exact quantities and explicit units, UTC instants with origin timezone where relevant, and stable IDs without lossy normalization. Preserve unknown separately from zero and absent.

# Testing

**Proposed; NotRun.** Advance and multiple settlement legs. For original USD 30 advance, Treasury independently evidences USD 30 transferred and Payables applies USD 20. Show USD 10 unapplied and never apply again after retry. A separately confirmed different-currency leg remains separate without qualified conversion; local observations cannot prove transfer. For this module, compare closure over `advance_application_request.rs`, `advance_reference.rs`, `advance_refund_reference.rs`, `advance_requirement.rs`, `advance_settlement_evidence.rs`, `reconciliation.rs`, `unapplied_advance_reference.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.

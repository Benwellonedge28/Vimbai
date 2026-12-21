<!-- Src Budgeting Integration interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `appropriation_reference.rs`, `availability_evidence.rs`, `budget_exception_reference.rs`, `budget_reference.rs`, `commitment_consumption.rs`, `commitment_reference.rs`, `commitment_release.rs`, `expenditure_request.rs`, `reconciliation.rs`. The pinned owner design declares `src/budgeting_integration/mod.rs` at line 1794.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Export stable approved interfaces for `appropriation_reference.rs`, `availability_evidence.rs`, `budget_exception_reference.rs`, `budget_reference.rs`, `commitment_consumption.rs`, `commitment_reference.rs`, `commitment_release.rs`, `expenditure_request.rs`, `reconciliation.rs`. Module registration must neither create records nor choose defaults for missing authorities. Treat requested, planned, owner-accepted and evidenced actual outcomes as distinct. Every match and write stays within authorized tenant, Book and operator scope. Verify the declared composition of these previously qualified child contracts: `appropriation_reference.rs`, `availability_evidence.rs`, `budget_exception_reference.rs`, `budget_reference.rs`, `commitment_consumption.rs`, `commitment_reference.rs`, `commitment_release.rs`, `expenditure_request.rs`, `reconciliation.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
approved budget and commitment authorities
   ↓
Src Budgeting Integration interface composition
   ↓
purchase eligibility and reconciliation
~~~

# Scalability

No semantic limit is imposed on valid Purchases records. Page or stream at a pinned snapshot within caller policy budgets; incomplete results carry continuation or explicit coverage.

# Determinism

Pin input revisions and effective instants; order by commitment identity and authoritative version. Do not use runtime wall-clock order as a business revision. Preserve historical editions after correction.

# Resource safety

Use safe Rust and checked arithmetic. Bound temporary buffers and locks; never hold a write lock through external work. Cancel at durable boundaries, and reconcile already-dispatched requests by original scoped ID.

# Errors

Distinguish InvalidInput, ScopeDenied, StaleRevision, Conflict, Unsupported and OutcomeUnknown. Surface qualified rejections separately from absent evidence or disconnected providers; report no confirmed effect until its owner receipt is known.

# Serialization

Use versioned serialization for approved envelope, period, currency and independent status receipts. Carry exact quantities and explicit units, UTC instants with origin timezone where relevant, and stable IDs without lossy normalization. Preserve unknown separately from zero and absent.

# Testing

**Proposed; NotRun.** Budget headroom after interrupted release. Budget owner reserved USD 50. Request USD 20 release then drop response. Keep headroom unresolved until qualified original cancellation/release is found; if it committed, release exactly once. Receipt or estimate from Purchase cannot approve spare budget. For this module, compare closure over `appropriation_reference.rs`, `availability_evidence.rs`, `budget_exception_reference.rs`, `budget_reference.rs`, `commitment_consumption.rs`, `commitment_reference.rs`, `commitment_release.rs`, `expenditure_request.rs`, `reconciliation.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.

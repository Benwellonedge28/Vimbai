<!-- Src Disputes interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `adjustment_reference.rs`, `dispute_reference.rs`, `disputed_invoice.rs`, `disputed_price.rs`, `disputed_purchase.rs`, `disputed_quality.rs`, `disputed_quantity.rs`, `evidence_package.rs`, `reconciliation.rs`, `resolution_reference.rs`. The pinned owner design declares `src/disputes/mod.rs` at line 1643.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Export stable approved interfaces for `adjustment_reference.rs`, `dispute_reference.rs`, `disputed_invoice.rs`, `disputed_price.rs`, `disputed_purchase.rs`, `disputed_quality.rs`, `disputed_quantity.rs`, `evidence_package.rs`, `reconciliation.rs`, `resolution_reference.rs`. Module registration must neither create records nor choose defaults for missing authorities. Treat requested, planned, owner-accepted and evidenced actual outcomes as distinct. Every match and write stays within authorized tenant, Book and operator scope. Verify the declared composition of these previously qualified child contracts: `adjustment_reference.rs`, `dispute_reference.rs`, `disputed_invoice.rs`, `disputed_price.rs`, `disputed_purchase.rs`, `disputed_quality.rs`, `disputed_quantity.rs`, `evidence_package.rs`, `reconciliation.rs`, `resolution_reference.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
authorized claimant and qualified supporting evidence
   ↓
Src Disputes interface composition
   ↓
restricted dispute and adjustment readers
~~~

# Scalability

No semantic limit is imposed on valid Purchases records. Page or stream at a pinned snapshot within caller policy budgets; incomplete results carry continuation or explicit coverage.

# Determinism

Pin input revisions and effective instants; order by case revision and accepted disposition. Do not use runtime wall-clock order as a business revision. Preserve historical editions after correction.

# Resource safety

Use safe Rust and checked arithmetic. Bound temporary buffers and locks; never hold a write lock through external work. Cancel at durable boundaries, and reconcile already-dispatched requests by original scoped ID.

# Errors

Distinguish InvalidInput, ScopeDenied, StaleRevision, Conflict, Unsupported and OutcomeUnknown. Surface qualified rejections separately from absent evidence or disconnected providers; report no confirmed effect until its owner receipt is known.

# Serialization

Use versioned serialization for case, affected scope, competing evidence and competent outcome. Carry exact quantities and explicit units, UTC instants with origin timezone where relevant, and stable IDs without lossy normalization. Preserve unknown separately from zero and absent.

# Testing

**Proposed; NotRun.** Return and credit are independent. Authorize return of two of nine accepted units, supplier receives one, independently issues credit for one, and no refund receipt exists. Keep each scope distinct; if the same return is replayed do not consume eligibility twice. Cancellation can cover only explicitly eligible outstanding units. For this module, compare closure over `adjustment_reference.rs`, `dispute_reference.rs`, `disputed_invoice.rs`, `disputed_price.rs`, `disputed_purchase.rs`, `disputed_quality.rs`, `disputed_quantity.rs`, `evidence_package.rs`, `reconciliation.rs`, `resolution_reference.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.

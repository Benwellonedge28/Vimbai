<!-- Src Lifecycle interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `acceptance_lifecycle.rs`, `adjustment_lifecycle.rs`, `invoice_lifecycle.rs`, `matching_lifecycle.rs`, `purchase_lifecycle.rs`, `receipt_lifecycle.rs`, `return_lifecycle.rs`, `transition.rs`, `transition_guard.rs`, `validation.rs`. The pinned owner design declares `src/lifecycle/mod.rs` at line 2039.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Export stable approved interfaces for `acceptance_lifecycle.rs`, `adjustment_lifecycle.rs`, `invoice_lifecycle.rs`, `matching_lifecycle.rs`, `purchase_lifecycle.rs`, `receipt_lifecycle.rs`, `return_lifecycle.rs`, `transition.rs`, `transition_guard.rs`, `validation.rs`. Module registration must neither create records nor choose defaults for missing authorities. Treat requested, planned, owner-accepted and evidenced actual outcomes as distinct. Every match and write stays within authorized tenant, Book and operator scope. Verify the declared composition of these previously qualified child contracts: `acceptance_lifecycle.rs`, `adjustment_lifecycle.rs`, `invoice_lifecycle.rs`, `matching_lifecycle.rs`, `purchase_lifecycle.rs`, `receipt_lifecycle.rs`, `return_lifecycle.rs`, `transition.rs`, `transition_guard.rs`, `validation.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
Purchases commands and independently qualified owner facts
   ↓
Src Lifecycle interface composition
   ↓
lifecycle and read projections
~~~

# Scalability

No semantic limit is imposed on valid Purchases records. Page or stream at a pinned snapshot within caller policy budgets; incomplete results carry continuation or explicit coverage.

# Determinism

Pin input revisions and effective instants; order by aggregate revision and causal operation. Do not use runtime wall-clock order as a business revision. Preserve historical editions after correction.

# Resource safety

Use safe Rust and checked arithmetic. Bound temporary buffers and locks; never hold a write lock through external work. Cancel at durable boundaries, and reconcile already-dispatched requests by original scoped ID.

# Errors

Distinguish InvalidInput, ScopeDenied, StaleRevision, Conflict, Unsupported and OutcomeUnknown. Surface qualified rejections separately from absent evidence or disconnected providers; report no confirmed effect until its owner receipt is known.

# Serialization

Use versioned serialization for purchase edition, per-authority state and durable outcome. Carry exact quantities and explicit units, UTC instants with origin timezone where relevant, and stable IDs without lossy normalization. Preserve unknown separately from zero and absent.

# Testing

**Proposed; NotRun.** Purchase confirmation and independent posting. After local approval, owner accepted invoice is evidenced but posting outcome unknown. Purchases shows approved and not yet confirmed posted, with no payment inferred. Recover by original bill/operation ID before reissue; new custody/stock/liability changes require their own receipts. For this module, compare closure over `acceptance_lifecycle.rs`, `adjustment_lifecycle.rs`, `invoice_lifecycle.rs`, `matching_lifecycle.rs`, `purchase_lifecycle.rs`, `receipt_lifecycle.rs`, `return_lifecycle.rs`, `transition.rs`, `transition_guard.rs`, `validation.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.

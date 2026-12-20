<!-- Src Offline interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `authority_snapshot.rs`, `credit_allocation_reference.rs`, `deferred_confirmation.rs`, `deferred_submission.rs`, `freshness_requirements.rs`, `local_basket.rs`, `local_customer_reference.rs`, `local_offering_snapshot.rs`, `local_order.rs`, `local_price_snapshot.rs`, `local_quotation.rs`, `local_return_request.rs`, `local_sale.rs`, `offline_capabilities.rs`, `offline_profile.rs`, `reconnect_reconciliation.rs`, `stock_allocation_reference.rs`. The pinned owner design declares `src/offline/mod.rs` at line 2383.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Export stable approved interfaces for `authority_snapshot.rs`, `credit_allocation_reference.rs`, `deferred_confirmation.rs`, `deferred_submission.rs`, `freshness_requirements.rs`, `local_basket.rs`, `local_customer_reference.rs`, `local_offering_snapshot.rs`, `local_order.rs`, `local_price_snapshot.rs`, `local_quotation.rs`, `local_return_request.rs`, `local_sale.rs`, `offline_capabilities.rs`, `offline_profile.rs`, `reconnect_reconciliation.rs`, `stock_allocation_reference.rs`. Module registration must neither create records nor choose defaults for missing authorities. Treat requested, planned, owner-accepted and evidenced actual outcomes as distinct. Every match and write stays within authorized tenant, Book and operator scope. Verify the declared composition of these previously qualified child contracts: `authority_snapshot.rs`, `credit_allocation_reference.rs`, `deferred_confirmation.rs`, `deferred_submission.rs`, `freshness_requirements.rs`, `local_basket.rs`, `local_customer_reference.rs`, `local_offering_snapshot.rs`, `local_order.rs`, `local_price_snapshot.rs`, `local_quotation.rs`, `local_return_request.rs`, `local_sale.rs`, `offline_capabilities.rs`, `offline_profile.rs`, `reconnect_reconciliation.rs`, `stock_allocation_reference.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
verified scoped device/context and fresh cache
   ↓
Src Offline interface composition
   ↓
approved provisional Sales capture and reconciliation
~~~

# Scalability

No semantic limit is imposed on valid Sales records. Page or stream at a pinned snapshot within caller policy budgets; incomplete results carry continuation or explicit coverage.

# Determinism

Pin input revisions and effective instants; order by scoped local sequence and committed owner outcome. Do not use runtime wall-clock order as a business revision. Preserve historical editions after correction.

# Resource safety

Use safe Rust and checked arithmetic. Bound temporary buffers and locks; never hold a write lock through external work. Cancel at durable boundaries, and reconcile already-dispatched requests by original scoped ID.

# Errors

Distinguish InvalidInput, ScopeDenied, StaleRevision, Conflict, Unsupported and OutcomeUnknown. Surface qualified rejections separately from absent evidence or disconnected providers; report no confirmed effect until its owner receipt is known.

# Serialization

Use versioned serialization for device epoch, scope, draft edition, original operation and expiry. Carry exact quantities and explicit units, UTC instants with origin timezone where relevant, and stable IDs without lossy normalization. Preserve unknown separately from zero and absent.

# Testing

**Proposed; NotRun.** Offline save and current authority. Capture authorized provisional sale then revoke device before reconnect. Sync acceptance does not permit protected mutation. Preserve eligible local history without counting sale as posted; compare fresh owner result under original operation on authorized replay. For this module, compare closure over `authority_snapshot.rs`, `credit_allocation_reference.rs`, `deferred_confirmation.rs`, `deferred_submission.rs`, `freshness_requirements.rs`, `local_basket.rs`, `local_customer_reference.rs`, `local_offering_snapshot.rs`, `local_order.rs`, `local_price_snapshot.rs`, `local_quotation.rs`, `local_return_request.rs`, `local_sale.rs`, `offline_capabilities.rs`, `offline_profile.rs`, `reconnect_reconciliation.rs`, `stock_allocation_reference.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.

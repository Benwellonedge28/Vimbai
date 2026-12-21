<!-- Src Promotions interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `bundle_reference.rs`, `campaign_reference.rs`, `coupon_reference.rs`, `discount_result_reference.rs`, `promotion_allocation_reference.rs`, `promotion_eligibility.rs`, `promotion_reference.rs`, `reconciliation.rs`, `redemption_evidence.rs`, `redemption_request.rs`, `voucher_reference.rs`. The pinned owner design declares `src/promotions/mod.rs` at line 1028.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Export stable approved interfaces for `bundle_reference.rs`, `campaign_reference.rs`, `coupon_reference.rs`, `discount_result_reference.rs`, `promotion_allocation_reference.rs`, `promotion_eligibility.rs`, `promotion_reference.rs`, `reconciliation.rs`, `redemption_evidence.rs`, `redemption_request.rs`, `voucher_reference.rs`. Module registration must neither create records nor choose defaults for missing authorities. Treat requested, planned, owner-accepted and evidenced actual outcomes as distinct. Every match and write stays within authorized tenant, Book and operator scope. Verify the declared composition of these previously qualified child contracts: `bundle_reference.rs`, `campaign_reference.rs`, `coupon_reference.rs`, `discount_result_reference.rs`, `promotion_allocation_reference.rs`, `promotion_eligibility.rs`, `promotion_reference.rs`, `reconciliation.rs`, `redemption_evidence.rs`, `redemption_request.rs`, `voucher_reference.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
approved promotion policy and owner consumption receipts
   ↓
Src Promotions interface composition
   ↓
Sales pricing/discount projection
~~~

# Scalability

No semantic limit is imposed on valid Sales records. Page or stream at a pinned snapshot within caller policy budgets; incomplete results carry continuation or explicit coverage.

# Determinism

Pin input revisions and effective instants; order by promotion, line and accepted receipt revision. Do not use runtime wall-clock order as a business revision. Preserve historical editions after correction.

# Resource safety

Use safe Rust and checked arithmetic. Bound temporary buffers and locks; never hold a write lock through external work. Cancel at durable boundaries, and reconcile already-dispatched requests by original scoped ID.

# Errors

Distinguish InvalidInput, ScopeDenied, StaleRevision, Conflict, Unsupported and OutcomeUnknown. Surface qualified rejections separately from absent evidence or disconnected providers; report no confirmed effect until its owner receipt is known.

# Serialization

Use versioned serialization for rule ID/edition, eligible quantity, exact allocation and receipt. Carry exact quantities and explicit units, UTC instants with origin timezone where relevant, and stable IDs without lossy normalization. Preserve unknown separately from zero and absent.

# Testing

**Proposed; NotRun.** Exact prices and discounts. Accept explicit USD 0.03 bundle allocation at USD 0.01 and USD 0.02 under approved policy; replay preserves both. Mixed currency without owner conversion and absent tax basis do not silently default. Draft override without approval cannot change accepted amount. For this module, compare closure over `bundle_reference.rs`, `campaign_reference.rs`, `coupon_reference.rs`, `discount_result_reference.rs`, `promotion_allocation_reference.rs`, `promotion_eligibility.rs`, `promotion_reference.rs`, `reconciliation.rs`, `redemption_evidence.rs`, `redemption_request.rs`, `voucher_reference.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.

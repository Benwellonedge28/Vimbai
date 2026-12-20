<!-- Src Loyalty interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `customer_membership_reference.rs`, `earning_request.rs`, `earning_result_reference.rs`, `expiry_reference.rs`, `programme_reference.rs`, `qualifying_sale.rs`, `reconciliation.rs`, `redemption_request.rs`, `redemption_result_reference.rs`, `reversal_reference.rs`, `reward_reference.rs`. The pinned owner design declares `src/loyalty/mod.rs` at line 1846.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Export stable approved interfaces for `customer_membership_reference.rs`, `earning_request.rs`, `earning_result_reference.rs`, `expiry_reference.rs`, `programme_reference.rs`, `qualifying_sale.rs`, `reconciliation.rs`, `redemption_request.rs`, `redemption_result_reference.rs`, `reversal_reference.rs`, `reward_reference.rs`. Module registration must neither create records nor choose defaults for missing authorities. Treat requested, planned, owner-accepted and evidenced actual outcomes as distinct. Every match and write stays within authorized tenant, Book and operator scope. Verify the declared composition of these previously qualified child contracts: `customer_membership_reference.rs`, `earning_request.rs`, `earning_result_reference.rs`, `expiry_reference.rs`, `programme_reference.rs`, `qualifying_sale.rs`, `reconciliation.rs`, `redemption_request.rs`, `redemption_result_reference.rs`, `reversal_reference.rs`, `reward_reference.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
qualified Sales facts and entitlement authority
   ↓
Src Loyalty interface composition
   ↓
loyalty request and reconciliation readers
~~~

# Scalability

No semantic limit is imposed on valid Sales records. Page or stream at a pinned snapshot within caller policy budgets; incomplete results carry continuation or explicit coverage.

# Determinism

Pin input revisions and effective instants; order by programme edition and scoped effect order. Do not use runtime wall-clock order as a business revision. Preserve historical editions after correction.

# Resource safety

Use safe Rust and checked arithmetic. Bound temporary buffers and locks; never hold a write lock through external work. Cancel at durable boundaries, and reconcile already-dispatched requests by original scoped ID.

# Errors

Distinguish InvalidInput, ScopeDenied, StaleRevision, Conflict, Unsupported and OutcomeUnknown. Surface qualified rejections separately from absent evidence or disconnected providers; report no confirmed effect until its owner receipt is known.

# Serialization

Use versioned serialization for member, programme, reward unit, operation and receipt status. Carry exact quantities and explicit units, UTC instants with origin timezone where relevant, and stable IDs without lossy normalization. Preserve unknown separately from zero and absent.

# Testing

**Proposed; NotRun.** Independent entitlements. An offline sale requests loyalty redemption and an elective plan upgrade. Capture intents once; do not consume points or change access until separate owner commitments. Retry unknown outcome with original request; no duplicated redemption or subscription. For this module, compare closure over `customer_membership_reference.rs`, `earning_request.rs`, `earning_result_reference.rs`, `expiry_reference.rs`, `programme_reference.rs`, `qualifying_sale.rs`, `reconciliation.rs`, `redemption_request.rs`, `redemption_result_reference.rs`, `reversal_reference.rs`, `reward_reference.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.

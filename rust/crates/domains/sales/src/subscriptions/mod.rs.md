<!-- Subscriptions; planned design only, no implementation claimed. -->

# Ownership

This file owns the subscriptions module public surface, including cancellation_request.rs, commercial_acceptance.rs, commercial_retention_offer.rs, downgrade_request.rs, plan_reference.rs, reconciliation.rs, renewal_opportunity.rs, subscription_creation_request.rs. The pinned owner design declares `src/subscriptions/mod.rs` at line 1400.

# Does not own

This file does not own Book or tenancy membership, legal qualification, funds custody, accounting recognition, ledger posting, or the mutable records maintained by an external owner.

# Invariants

Export stable approved interfaces for `cancellation_request.rs`, `commercial_acceptance.rs`, `commercial_retention_offer.rs`, `downgrade_request.rs`, `plan_reference.rs`, `reconciliation.rs`, `renewal_opportunity.rs`, `subscription_creation_request.rs`, `subscription_offer.rs`, `subscription_reference.rs`, `upgrade_request.rs`. Module registration must neither create records nor choose defaults for missing authorities. Treat requested, planned, owner-accepted and evidenced actual outcomes as distinct. Every match and write stays within authorized tenant, Book and operator scope.

# Integration

~~~text
qualified subscription authority and commercial terms
   ↓
Subscriptions
   ↓
Sales proposal and entitlement readers
~~~

# Scalability

No semantic limit is imposed on valid Sales records. Page or stream at a pinned snapshot within caller policy budgets; incomplete results carry continuation or explicit coverage.

# Determinism

Pin input revisions and effective instants; order by subscription scope and accepted command identity. Do not use runtime wall-clock order as a business revision. Preserve historical editions after correction.

# Resource safety

Use safe Rust and checked arithmetic. Bound temporary buffers and locks; never hold a write lock through external work. Cancel at durable boundaries, and reconcile already-dispatched requests by original scoped ID.

# Errors

Distinguish InvalidInput, ScopeDenied, StaleRevision, Conflict, Unsupported and OutcomeUnknown. Surface qualified rejections separately from absent evidence or disconnected providers; report no confirmed effect until its owner receipt is known.

# Serialization

Use versioned serialization for commercial operation, plan edition and independent entitlement/billing evidence. Carry exact quantities and explicit units, UTC instants with origin timezone where relevant, and stable IDs without lossy normalization. Preserve unknown separately from zero and absent.

# Testing

**Proposed; NotRun.** Independent entitlements. An offline sale requests loyalty redemption and an elective plan upgrade. Capture intents once; do not consume points or change access until separate owner commitments. Retry unknown outcome with original request; no duplicated redemption or subscription. For subscriptions, run the following synthetic assertion without contacting real owners or providers: Run an isolated use-site check importing the documented surface for cancellation_request.rs, commercial_acceptance.rs, commercial_retention_offer.rs, downgrade_request.rs, plan_reference.rs, reconciliation.rs, renewal_opportunity.rs, subscription_creation_request.rs. The module import alone must leave owner records and effect counts unchanged. Run the explicit archived-case call through its typed boundary and verify no silent substitution of missing owner evidence.

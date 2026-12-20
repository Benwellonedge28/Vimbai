<!-- Src Purchases interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `acquisition_date.rs`, `closure.rs`, `completion.rs`, `confirmation.rs`, `participants.rs`, `purchase.rs`, `purchase_date.rs`, `purchase_purpose.rs`, `purchase_reference.rs`, `purchase_revision.rs`, `purchase_source.rs`, `purchase_type.rs`, `validation.rs`. The pinned owner design declares `src/purchases/mod.rs` at line 612.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Export stable approved interfaces for `acquisition_date.rs`, `amendments`, `closure.rs`, `completion.rs`, `confirmation.rs`, `creation`, `participants.rs`, `purchase.rs`, `purchase_date.rs`, `purchase_purpose.rs`, `purchase_reference.rs`, `purchase_revision.rs`, `purchase_source.rs`, `purchase_type.rs`, `validation.rs`. Module registration must neither create records nor choose defaults for missing authorities. Treat requested, planned, owner-accepted and evidenced actual outcomes as distinct. Every match and write stays within authorized tenant, Book and operator scope. Verify the declared composition of these previously qualified child contracts: `acquisition_date.rs`, `closure.rs`, `completion.rs`, `confirmation.rs`, `participants.rs`, `purchase.rs`, `purchase_date.rs`, `purchase_purpose.rs`, `purchase_reference.rs`, `purchase_revision.rs`, `purchase_source.rs`, `purchase_type.rs`, `validation.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
approved source terms and qualified owner effects
   ↓
Src Purchases interface composition
   ↓
Purchases operation and scope readers
~~~

# Scalability

No semantic limit is imposed on valid Purchases records. Page or stream at a pinned snapshot within caller policy budgets; incomplete results carry continuation or explicit coverage.

# Determinism

Pin input revisions and effective instants; order by purchase, source and accepted version. Do not use runtime wall-clock order as a business revision. Preserve historical editions after correction.

# Resource safety

Use safe Rust and checked arithmetic. Bound temporary buffers and locks; never hold a write lock through external work. Cancel at durable boundaries, and reconcile already-dispatched requests by original scoped ID.

# Errors

Distinguish InvalidInput, ScopeDenied, StaleRevision, Conflict, Unsupported and OutcomeUnknown. Surface qualified rejections separately from absent evidence or disconnected providers; report no confirmed effect until its owner receipt is known.

# Serialization

Use versioned serialization for purchase ID, type, original intent, revision and stage statuses. Carry exact quantities and explicit units, UTC instants with origin timezone where relevant, and stable IDs without lossy normalization. Preserve unknown separately from zero and absent.

# Testing

**Proposed; NotRun.** Purchase confirmation and independent posting. After local approval, owner accepted invoice is evidenced but posting outcome unknown. Purchases shows approved and not yet confirmed posted, with no payment inferred. Recover by original bill/operation ID before reissue; new custody/stock/liability changes require their own receipts. For this module, compare closure over `acquisition_date.rs`, `closure.rs`, `completion.rs`, `confirmation.rs`, `participants.rs`, `purchase.rs`, `purchase_date.rs`, `purchase_purpose.rs`, `purchase_reference.rs`, `purchase_revision.rs`, `purchase_source.rs`, `purchase_type.rs`, `validation.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.

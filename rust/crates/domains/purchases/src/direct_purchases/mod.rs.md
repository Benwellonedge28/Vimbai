<!-- Src Direct Purchases interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `direct_purchase.rs`, `immediate_acquisition.rs`, `purchase_confirmation.rs`, `purchase_intent.rs`, `receipt_capture.rs`, `supplier_observation.rs`, `validation.rs`. The pinned owner design declares `src/direct_purchases/mod.rs` at line 702.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Export stable approved interfaces for `authority_requirements.rs`, `direct_purchase.rs`, `immediate_acquisition.rs`, `purchase_confirmation.rs`, `purchase_intent.rs`, `receipt_capture.rs`, `supplier_observation.rs`, `validation.rs`. Module registration must neither create records nor choose defaults for missing authorities. Treat requested, planned, owner-accepted and evidenced actual outcomes as distinct. Every match and write stays within authorized tenant, Book and operator scope. Verify the declared composition of these previously qualified child contracts: `direct_purchase.rs`, `immediate_acquisition.rs`, `purchase_confirmation.rs`, `purchase_intent.rs`, `receipt_capture.rs`, `supplier_observation.rs`, `validation.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
authorized direct policy and buyer evidence
   ↓
Src Direct Purchases interface composition
   ↓
purchase capture and qualification readers
~~~

# Scalability

No semantic limit is imposed on valid Purchases records. Page or stream at a pinned snapshot within caller policy budgets; incomplete results carry continuation or explicit coverage.

# Determinism

Pin input revisions and effective instants; order by operation and authority revision. Do not use runtime wall-clock order as a business revision. Preserve historical editions after correction.

# Resource safety

Use safe Rust and checked arithmetic. Bound temporary buffers and locks; never hold a write lock through external work. Cancel at durable boundaries, and reconcile already-dispatched requests by original scoped ID.

# Errors

Distinguish InvalidInput, ScopeDenied, StaleRevision, Conflict, Unsupported and OutcomeUnknown. Surface qualified rejections separately from absent evidence or disconnected providers; report no confirmed effect until its owner receipt is known.

# Serialization

Use versioned serialization for intent, scope, source receipt type/edition and status. Carry exact quantities and explicit units, UTC instants with origin timezone where relevant, and stable IDs without lossy normalization. Preserve unknown separately from zero and absent.

# Testing

**Proposed; NotRun.** Supplier identity and Book scope. Give two Books a supplier named Market Supply and the same supplier invoice number from different qualified issuers. The records remain distinct. A profile change from Hustle to Sole Trader in the same Book preserves history without adding authority; a separate Company Book never inherits supplier approval. For this module, compare closure over `direct_purchase.rs`, `immediate_acquisition.rs`, `purchase_confirmation.rs`, `purchase_intent.rs`, `receipt_capture.rs`, `supplier_observation.rs`, `validation.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.

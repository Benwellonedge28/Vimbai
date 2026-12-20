<!-- Src Courier interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `collection_confirmation.rs`, `collection_request.rs`, `delivery_assignment.rs`, `delivery_attempt.rs`, `failed_delivery.rs`, `parcel_acceptance.rs`, `parcel_reconciliation.rs`, `parcel_reference.rs`, `recipient_confirmation.rs`, `return_to_sender.rs`, `shipment_binding.rs`, `sorting_reference.rs`. The pinned owner design declares `src/courier/mod.rs` at line 1506.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Export stable approved interfaces for `collection_confirmation.rs`, `collection_request.rs`, `delivery_assignment.rs`, `delivery_attempt.rs`, `failed_delivery.rs`, `parcel_acceptance.rs`, `parcel_reconciliation.rs`, `parcel_reference.rs`, `recipient_confirmation.rs`, `return_to_sender.rs`, `shipment_binding.rs`, `sorting_reference.rs`. Module registration must neither create records nor choose defaults for missing authorities. Treat requested, planned, owner-accepted and evidenced actual outcomes as distinct. Every match and write stays within authorized tenant, Book and operator scope. Verify the declared composition of these previously qualified child contracts: `collection_confirmation.rs`, `collection_request.rs`, `delivery_assignment.rs`, `delivery_attempt.rs`, `failed_delivery.rs`, `parcel_acceptance.rs`, `parcel_reconciliation.rs`, `parcel_reference.rs`, `recipient_confirmation.rs`, `return_to_sender.rs`, `shipment_binding.rs`, `sorting_reference.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
approved parcel dispatch and custody evidence
   ↓
Src Courier interface composition
   ↓
parcel journey readers
~~~

# Scalability

No semantic limit is imposed on valid Transport records. Page or stream at a pinned snapshot within caller policy budgets; incomplete results carry continuation or explicit coverage.

# Determinism

Pin input revisions and effective instants; order by parcel and immutable attempt sequence. Do not use runtime wall-clock order as a business revision. Preserve historical editions after correction.

# Resource safety

Use safe Rust and checked arithmetic. Bound temporary buffers and locks; never hold a write lock through external work. Cancel at durable boundaries, and reconcile already-dispatched requests by original scoped ID.

# Errors

Distinguish InvalidInput, ScopeDenied, StaleRevision, Conflict, Unsupported and OutcomeUnknown. Surface qualified rejections separately from absent evidence or disconnected providers; report no confirmed effect until its owner receipt is known.

# Serialization

Use versioned serialization for parcel ID, occurrence, attempt ID, recipient scope and status. Carry exact quantities and explicit units, UTC instants with origin timezone where relevant, and stable IDs without lossy normalization. Preserve unknown separately from zero and absent.

# Testing

**Proposed; NotRun.** Delivery and return receipts. A planned courier attempt plus photo reference and coordinates is not delivery. A verified recipient accepts three of four parcels; route the fourth to a separately documented redelivery attempt and, if accepted by sender on return, mark returned without creating refund or restock. For this module, compare closure over `collection_confirmation.rs`, `collection_request.rs`, `delivery_assignment.rs`, `delivery_attempt.rs`, `failed_delivery.rs`, `parcel_acceptance.rs`, `parcel_reconciliation.rs`, `parcel_reference.rs`, `recipient_confirmation.rs`, `return_to_sender.rs`, `shipment_binding.rs`, `sorting_reference.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.

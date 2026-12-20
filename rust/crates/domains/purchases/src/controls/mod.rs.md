<!-- Src Controls interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `budget_control_reference.rs`, `control_definition.rs`, `duplicate_invoice_control.rs`, `duplicate_purchase_control.rs`, `missing_document_control.rs`, `price_variance_control.rs`, `quantity_variance_control.rs`, `related_party_control.rs`, `segregation_of_duties.rs`, `split_purchase_detection.rs`, `supplier_change_control.rs`, `unauthorised_purchase_control.rs`, `validation.rs`. The pinned owner design declares `src/controls/mod.rs` at line 1991.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Export stable approved interfaces for `authority_requirements.rs`, `budget_control_reference.rs`, `control_definition.rs`, `duplicate_invoice_control.rs`, `duplicate_purchase_control.rs`, `missing_document_control.rs`, `price_variance_control.rs`, `quantity_variance_control.rs`, `related_party_control.rs`, `segregation_of_duties.rs`, `split_purchase_detection.rs`, `supplier_change_control.rs`, `unauthorised_purchase_control.rs`, `validation.rs`. Module registration must neither create records nor choose defaults for missing authorities. Treat requested, planned, owner-accepted and evidenced actual outcomes as distinct. Every match and write stays within authorized tenant, Book and operator scope. Verify the declared composition of these previously qualified child contracts: `budget_control_reference.rs`, `control_definition.rs`, `duplicate_invoice_control.rs`, `duplicate_purchase_control.rs`, `missing_document_control.rs`, `price_variance_control.rs`, `quantity_variance_control.rs`, `related_party_control.rs`, `segregation_of_duties.rs`, `split_purchase_detection.rs`, `supplier_change_control.rs`, `unauthorised_purchase_control.rs`, `validation.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
approved scopes and independent qualification outcomes
   ↓
Src Controls interface composition
   ↓
purchase transition validators
~~~

# Scalability

No semantic limit is imposed on valid Purchases records. Page or stream at a pinned snapshot within caller policy budgets; incomplete results carry continuation or explicit coverage.

# Determinism

Pin input revisions and effective instants; order by scope and qualified input version. Do not use runtime wall-clock order as a business revision. Preserve historical editions after correction.

# Resource safety

Use safe Rust and checked arithmetic. Bound temporary buffers and locks; never hold a write lock through external work. Cancel at durable boundaries, and reconcile already-dispatched requests by original scoped ID.

# Errors

Distinguish InvalidInput, ScopeDenied, StaleRevision, Conflict, Unsupported and OutcomeUnknown. Surface qualified rejections separately from absent evidence or disconnected providers; report no confirmed effect until its owner receipt is known.

# Serialization

Use versioned serialization for policy edition, authority, evaluated revision and decision kind. Carry exact quantities and explicit units, UTC instants with origin timezone where relevant, and stable IDs without lossy normalization. Preserve unknown separately from zero and absent.

# Testing

**Proposed; NotRun.** Approval tied to exact revision. Approve PO for 12 units at USD 2.50. Change supplier or price on revision V2 and replay V1 approval. Refuse the stale approval and do not reserve, receive, match or post. New scoped approval qualifies only after proper owner checks. For this module, compare closure over `budget_control_reference.rs`, `control_definition.rs`, `duplicate_invoice_control.rs`, `duplicate_purchase_control.rs`, `missing_document_control.rs`, `price_variance_control.rs`, `quantity_variance_control.rs`, `related_party_control.rs`, `segregation_of_duties.rs`, `split_purchase_detection.rs`, `supplier_change_control.rs`, `unauthorised_purchase_control.rs`, `validation.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.

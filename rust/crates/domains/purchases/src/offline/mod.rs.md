<!-- Src Offline interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `cached_catalogue_references.rs`, `cached_purchase_orders.rs`, `cached_supplier_references.rs`, `capabilities.rs`, `delegated_authority.rs`, `expiry.rs`, `local_authority.rs`, `offline_approval_evidence.rs`, `offline_invoice_capture.rs`, `offline_matching.rs`, `offline_purchase_capture.rs`, `offline_receipt_capture.rs`, `pending_operations.rs`, `restrictions.rs`, `validation.rs`. The pinned owner design declares `src/offline/mod.rs` at line 2449.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

A transport ACK is not stock acceptance, posting, payment or compliance. Recheck current authority after reconnect; do not widen supplier or Book scope through an offline message. Expose the mapped local interfaces: `cached_catalogue_references.rs`, `cached_purchase_orders.rs`, `cached_supplier_references.rs`, `capabilities.rs`, `delegated_authority.rs`, `expiry.rs`, `local_authority.rs`, `offline_approval_evidence.rs`, `offline_invoice_capture.rs`, `offline_matching.rs`, `offline_purchase_capture.rs`, `offline_receipt_capture.rs`, `pending_operations.rs`, `restrictions.rs`, `validation.rs`. Loading a module does not activate permissions or change durable state. Verify the declared composition of these previously qualified child contracts: `cached_catalogue_references.rs`, `cached_purchase_orders.rs`, `cached_supplier_references.rs`, `capabilities.rs`, `delegated_authority.rs`, `expiry.rs`, `local_authority.rs`, `offline_approval_evidence.rs`, `offline_invoice_capture.rs`, `offline_matching.rs`, `offline_purchase_capture.rs`, `offline_receipt_capture.rs`, `pending_operations.rs`, `restrictions.rs`, `validation.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
authorized purchase-event evidence and current audience
   ↓
Src Offline interface composition
   ↓
owned inventory, payables and reporting interfaces
~~~

# Scalability

No semantic limit is imposed on eligible offline module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `AuthorityStale`, `OwnerUnconfirmed`, `DisclosureDenied`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `event_id`, `scope_ref`, `decision_revision`, `accepted_quantity`, `owner_outcome_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. Offline receipt upload succeeds before inspection. Reader sees received-provisional, not stock or liability accepted. For this module, compare closure over `cached_catalogue_references.rs`, `cached_purchase_orders.rs`, `cached_supplier_references.rs`, `capabilities.rs`, `delegated_authority.rs`, `expiry.rs`, `local_authority.rs`, `offline_approval_evidence.rs`, `offline_invoice_capture.rs`, `offline_matching.rs`, `offline_purchase_capture.rs`, `offline_receipt_capture.rs`, `pending_operations.rs`, `restrictions.rs`, `validation.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.

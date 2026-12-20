<!-- Src Privacy interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `classification_reference.rs`, `commercial_confidentiality.rs`, `employee_information.rs`, `export_validation.rs`, `price_confidentiality.rs`, `purchaser_information.rs`, `retention_reference.rs`, `selective_disclosure.rs`, `supplier_information.rs`. The pinned owner design declares `src/privacy/mod.rs` at line 2681.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

A transport ACK is not stock acceptance, posting, payment or compliance. Recheck current authority after reconnect; do not widen supplier or Book scope through an offline message. Expose the mapped local interfaces: `classification_reference.rs`, `commercial_confidentiality.rs`, `employee_information.rs`, `export_validation.rs`, `price_confidentiality.rs`, `purchaser_information.rs`, `redaction_requirements.rs`, `retention_reference.rs`, `selective_disclosure.rs`, `supplier_information.rs`. Loading a module does not activate permissions or change durable state. Verify the declared composition of these previously qualified child contracts: `classification_reference.rs`, `commercial_confidentiality.rs`, `employee_information.rs`, `export_validation.rs`, `price_confidentiality.rs`, `purchaser_information.rs`, `retention_reference.rs`, `selective_disclosure.rs`, `supplier_information.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
authorized purchase-event evidence and current audience
   ↓
Src Privacy interface composition
   ↓
owned inventory, payables and reporting interfaces
~~~

# Scalability

No semantic limit is imposed on eligible privacy module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `AuthorityStale`, `OwnerUnconfirmed`, `DisclosureDenied`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `event_id`, `scope_ref`, `decision_revision`, `accepted_quantity`, `owner_outcome_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. Offline receipt upload succeeds before inspection. Reader sees received-provisional, not stock or liability accepted. For this module, compare closure over `classification_reference.rs`, `commercial_confidentiality.rs`, `employee_information.rs`, `export_validation.rs`, `price_confidentiality.rs`, `purchaser_information.rs`, `retention_reference.rs`, `selective_disclosure.rs`, `supplier_information.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.

<!-- Src Synchronisation interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `adjustment_exchange.rs`, `conflict_classification.rs`, `conflict_resolution.rs`, `dependency_tracking.rs`, `document_evidence_exchange.rs`, `duplicate_confirmation.rs`, `matching_exchange.rs`, `operation_exchange.rs`, `purchase_revision_exchange.rs`, `receipt_exchange.rs`, `return_exchange.rs`, `verification.rs`. The pinned owner design declares `src/synchronisation/mod.rs` at line 2489.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

A transport ACK is not stock acceptance, posting, payment or compliance. Recheck current authority after reconnect; do not widen supplier or Book scope through an offline message. Expose the mapped local interfaces: `adjustment_exchange.rs`, `conflict_classification.rs`, `conflict_resolution.rs`, `dependency_tracking.rs`, `document_evidence_exchange.rs`, `duplicate_confirmation.rs`, `matching_exchange.rs`, `operation_exchange.rs`, `purchase_revision_exchange.rs`, `receipt_exchange.rs`, `return_exchange.rs`, `verification.rs`. Loading a module does not activate permissions or change durable state. Verify the declared composition of these previously qualified child contracts: `adjustment_exchange.rs`, `conflict_classification.rs`, `conflict_resolution.rs`, `dependency_tracking.rs`, `document_evidence_exchange.rs`, `duplicate_confirmation.rs`, `matching_exchange.rs`, `operation_exchange.rs`, `purchase_revision_exchange.rs`, `receipt_exchange.rs`, `return_exchange.rs`, `verification.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
authorized purchase-event evidence and current audience
   ↓
Src Synchronisation interface composition
   ↓
owned inventory, payables and reporting interfaces
~~~

# Scalability

No semantic limit is imposed on eligible synchronisation module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `AuthorityStale`, `OwnerUnconfirmed`, `DisclosureDenied`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `event_id`, `scope_ref`, `decision_revision`, `accepted_quantity`, `owner_outcome_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. Offline receipt upload succeeds before inspection. Reader sees received-provisional, not stock or liability accepted. For this module, compare closure over `adjustment_exchange.rs`, `conflict_classification.rs`, `conflict_resolution.rs`, `dependency_tracking.rs`, `document_evidence_exchange.rs`, `duplicate_confirmation.rs`, `matching_exchange.rs`, `operation_exchange.rs`, `purchase_revision_exchange.rs`, `receipt_exchange.rs`, `return_exchange.rs`, `verification.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.

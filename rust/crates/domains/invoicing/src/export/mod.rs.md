<!-- Src Export interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `customer_export.rs`, `export_receipt.rs`, `export_request.rs`, `export_scope.rs`, `historical_export.rs`, `invoice_export.rs`, `redaction_binding.rs`, `settlement_export.rs`, `structured_document_export.rs`, `subscription_export.rs`. The pinned owner design declares `src/export/mod.rs` at line 1994.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Qualify audience, document edition and protected fields. Format validation, generation, dispatch, acknowledged receipt and acceptance are independent; no actual submissions or communications. Use approved verification providers, never infer acceptance from format or integrity. Expose declared child interfaces: `customer_export.rs`, `export_receipt.rs`, `export_request.rs`, `export_scope.rs`, `historical_export.rs`, `invoice_export.rs`, `redaction_binding.rs`, `settlement_export.rs`, `structured_document_export.rs`, `subscription_export.rs`. Import is inert and cannot approve or move money. Verify the declared composition of these previously qualified child contracts: `customer_export.rs`, `export_receipt.rs`, `export_request.rs`, `export_scope.rs`, `historical_export.rs`, `invoice_export.rs`, `redaction_binding.rs`, `settlement_export.rs`, `structured_document_export.rs`, `subscription_export.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
qualified issued document and versioned mapping policy
   ↓
Src Export interface composition
   ↓
reviewed format, delivery and evidence outcomes
~~~

# Scalability

No semantic limit is imposed on eligible export module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `DeliveryUnverified`, `MappingUnsupported`, `AuthorityDenied`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `InvoiceId`, `Edition`, `FormatEdition`, `AudienceRef`, `SourceEvidence`, `IntegrityStatus`, `ProviderReceipt`, `Outcome`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. A structurally valid invoice is rendered but dispatch evidence is absent. Keep Generated rather than Delivered; imported copies cannot create new issued invoice numbers. For this module, compare closure over `customer_export.rs`, `export_receipt.rs`, `export_request.rs`, `export_scope.rs`, `historical_export.rs`, `invoice_export.rs`, `redaction_binding.rs`, `settlement_export.rs`, `structured_document_export.rs`, `subscription_export.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.

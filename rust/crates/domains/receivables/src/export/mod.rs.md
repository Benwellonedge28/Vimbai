<!-- Src Export interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `ageing_report_export.rs`, `collection_report_export.rs`, `export_receipt.rs`, `impairment_report_export.rs`, `recovery_report_export.rs`. The pinned owner design declares `src/export/mod.rs` at line 2910.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Extraction or import returns candidate data. Preserve exact source and issued original; do not infer precision, counterparty match or financial state from text. Block migration on qualified identity or lifecycle disagreement, not only totals. Expose declared child interfaces: `accounting_export_binding.rs`, `ageing_report_export.rs`, `collection_report_export.rs`, `debtor_register_export.rs`, `export_receipt.rs`, `export_request.rs`, `export_scope.rs`, `impairment_report_export.rs`, `open_item_export.rs`, `receivable_register_export.rs`, `recovery_report_export.rs`, `redaction_binding.rs`. Import is inert and cannot approve or move money. Verify the declared composition of these previously qualified child contracts: `ageing_report_export.rs`, `collection_report_export.rs`, `export_receipt.rs`, `impairment_report_export.rs`, `recovery_report_export.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
original source documents, historical records and mapping
   ↓
Src Export interface composition
   ↓
reviewed intake or cutover
~~~

# Scalability

No semantic limit is imposed on eligible export module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `MappingAmbiguous`, `PrecisionUnknown`, `DocumentUnreviewed`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `SourceRef`, `LegacyId`, `Scope`, `OwnerRef`, `ExactAmount`, `Currency`, `MappingEdition`, `SourceStatus`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. An OCR candidate amount is uncertain, so no receivable movement is accepted. Two snapshots with same totals but swapped debtors block cutover. For this module, compare closure over `ageing_report_export.rs`, `collection_report_export.rs`, `export_receipt.rs`, `impairment_report_export.rs`, `recovery_report_export.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.

<!-- Src Export interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `donation_export.rs`, `donor_export.rs`, `donor_report_export.rs`, `export_receipt.rs`, `export_request.rs`, `export_scope.rs`, `fund_export.rs`, `impact_export.rs`, `programme_export.rs`, `redaction_binding.rs`, `regulatory_export_binding.rs`. The pinned owner design declares `src/export/mod.rs` at line 2294.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Preserve donor restrictions, beneficiaries and original IDs at migration, and use fresh authority for exports. Export, restore and replay cannot create funds or return revoked grants. Expose the mapped local interfaces: `donation_export.rs`, `donor_export.rs`, `donor_report_export.rs`, `export_receipt.rs`, `export_request.rs`, `export_scope.rs`, `fund_export.rs`, `grant_export.rs`, `impact_export.rs`, `programme_export.rs`, `redaction_binding.rs`, `regulatory_export_binding.rs`. Merely importing the module performs no persistence, notification or payment. Verify the declared composition of these previously qualified child contracts: `donation_export.rs`, `donor_export.rs`, `donor_report_export.rs`, `export_receipt.rs`, `export_request.rs`, `export_scope.rs`, `fund_export.rs`, `impact_export.rs`, `programme_export.rs`, `redaction_binding.rs`, `regulatory_export_binding.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
scoped immutable source and approved recovery evidence
   ↓
Src Export interface composition
   ↓
authorized export or recovered reconciliation
~~~

# Scalability

No semantic limit is imposed on eligible export module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `MigrationLinkMismatch`, `StaleWriter`, `ScopeDenied`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `source_record_id`, `operation_id`, `writer_epoch`, `scope_ref`, `resume_cursor`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. Equal archive and source counts with one changed restriction fails cutover. A restored device with revoked grant cannot resume exports. For this module, compare closure over `donation_export.rs`, `donor_export.rs`, `donor_report_export.rs`, `export_receipt.rs`, `export_request.rs`, `export_scope.rs`, `fund_export.rs`, `impact_export.rs`, `programme_export.rs`, `redaction_binding.rs`, `regulatory_export_binding.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.

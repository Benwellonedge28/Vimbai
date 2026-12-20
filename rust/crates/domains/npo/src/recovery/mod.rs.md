<!-- Src Recovery interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `duplicate_operation_detection.rs`, `interrupted_distribution.rs`, `interrupted_donation.rs`, `interrupted_fund_allocation.rs`, `interrupted_pledge_processing.rs`, `interrupted_receipt_issuance.rs`, `interrupted_restriction_release.rs`, `reconciliation_plan.rs`, `recovery_context.rs`, `recovery_evidence.rs`, `recovery_verification.rs`, `uncertain_accounting_outcome.rs`. The pinned owner design declares `src/recovery/mod.rs` at line 2059.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Preserve donor restrictions, beneficiaries and original IDs at migration, and use fresh authority for exports. Export, restore and replay cannot create funds or return revoked grants. Expose the mapped local interfaces: `duplicate_operation_detection.rs`, `interrupted_distribution.rs`, `interrupted_donation.rs`, `interrupted_fund_allocation.rs`, `interrupted_grant_drawdown.rs`, `interrupted_pledge_processing.rs`, `interrupted_receipt_issuance.rs`, `interrupted_restriction_release.rs`, `reconciliation_plan.rs`, `recovery_context.rs`, `recovery_evidence.rs`, `recovery_verification.rs`, `uncertain_accounting_outcome.rs`. Merely importing the module performs no persistence, notification or payment. Verify the declared composition of these previously qualified child contracts: `duplicate_operation_detection.rs`, `interrupted_distribution.rs`, `interrupted_donation.rs`, `interrupted_fund_allocation.rs`, `interrupted_pledge_processing.rs`, `interrupted_receipt_issuance.rs`, `interrupted_restriction_release.rs`, `reconciliation_plan.rs`, `recovery_context.rs`, `recovery_evidence.rs`, `recovery_verification.rs`, `uncertain_accounting_outcome.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
scoped immutable source and approved recovery evidence
   ↓
Src Recovery interface composition
   ↓
authorized export or recovered reconciliation
~~~

# Scalability

No semantic limit is imposed on eligible recovery module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `MigrationLinkMismatch`, `StaleWriter`, `ScopeDenied`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `source_record_id`, `operation_id`, `writer_epoch`, `scope_ref`, `resume_cursor`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. Equal archive and source counts with one changed restriction fails cutover. A restored device with revoked grant cannot resume exports. For this module, compare closure over `duplicate_operation_detection.rs`, `interrupted_distribution.rs`, `interrupted_donation.rs`, `interrupted_fund_allocation.rs`, `interrupted_pledge_processing.rs`, `interrupted_receipt_issuance.rs`, `interrupted_restriction_release.rs`, `reconciliation_plan.rs`, `recovery_context.rs`, `recovery_evidence.rs`, `recovery_verification.rs`, `uncertain_accounting_outcome.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.

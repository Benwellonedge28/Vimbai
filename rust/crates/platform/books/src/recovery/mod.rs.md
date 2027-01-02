<!-- Src Recovery interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `damaged_content.rs`, `incomplete_container.rs`, `interrupted_backup.rs`, `interrupted_import.rs`, `interrupted_migration.rs`, `interrupted_restoration.rs`, `orphaned_staging.rs`, `reconciliation.rs`, `recovery_plan.rs`, `recovery_report.rs`. The pinned owner design declares `src/recovery/mod.rs` at line 1559.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Restored data and writer authority are separate. Retain unsynced edits as pending and reconcile by their original operation IDs; do not restore grants from a backup. Expose only these mapped local interfaces: `damaged_content.rs`, `incomplete_container.rs`, `interrupted_backup.rs`, `interrupted_export.rs`, `interrupted_import.rs`, `interrupted_migration.rs`, `interrupted_restoration.rs`, `orphaned_staging.rs`, `reconciliation.rs`, `recovery_plan.rs`, `recovery_report.rs`. Importing the module changes no authority or durable state. Verify the declared composition of these previously qualified child contracts: `damaged_content.rs`, `incomplete_container.rs`, `interrupted_backup.rs`, `interrupted_import.rs`, `interrupted_migration.rs`, `interrupted_restoration.rs`, `orphaned_staging.rs`, `reconciliation.rs`, `recovery_plan.rs`, `recovery_report.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
verified Book snapshot and current authority
   ↓
Src Recovery interface composition
   ↓
isolated restore and explicit writer activation review
~~~

# Scalability

No semantic limit is imposed on eligible recovery module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `RestoreUnverified`, `StaleWriter`, `OutcomeUnknown`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `snapshot_revision`, `backup_ref`, `original_operation_id`, `writer_epoch`, `evidence_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. Restore yesterday's Book to a new device after access was revoked. The restore grants no write authority and the archive does not reactivate sync or posting. For this module, compare closure over `damaged_content.rs`, `incomplete_container.rs`, `interrupted_backup.rs`, `interrupted_import.rs`, `interrupted_migration.rs`, `interrupted_restoration.rs`, `orphaned_staging.rs`, `reconciliation.rs`, `recovery_plan.rs`, `recovery_report.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.

## As built, 2027-01-02

Built in `mod.rs`.

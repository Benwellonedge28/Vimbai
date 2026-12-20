<!-- Src Recovery interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `interrupted_composition.rs`, `interrupted_distribution.rs`, `interrupted_generation.rs`, `interrupted_rendering.rs`, `interrupted_snapshot_acquisition.rs`, `interrupted_validation.rs`, `missed_schedule_recovery.rs`, `orphan_artifact_reconciliation.rs`, `partial_report_recovery.rs`, `recovery_context.rs`, `recovery_evidence.rs`, `recovery_plan.rs`, `recovery_verification.rs`, `uncertain_delivery.rs`. The pinned owner design declares `src/recovery/mod.rs` at line 2693.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Treat events as input, not audit or execution receipt. Deduplicate by owner+event ID and qualify gap-free watermark. Use cooperative cancellation and resolve lost receipts by original operation; restore does not reactivate writer or recipient permission. Expose only declared child interfaces: `interrupted_composition.rs`, `interrupted_distribution.rs`, `interrupted_generation.rs`, `interrupted_publication.rs`, `interrupted_rendering.rs`, `interrupted_snapshot_acquisition.rs`, `interrupted_validation.rs`, `missed_schedule_recovery.rs`, `orphan_artifact_reconciliation.rs`, `partial_report_recovery.rs`, `recovery_context.rs`, `recovery_evidence.rs`, `recovery_plan.rs`, `recovery_verification.rs`, `uncertain_delivery.rs`. Import does not render, publish, transmit or grant access. Verify the declared composition of these previously qualified child contracts: `interrupted_composition.rs`, `interrupted_distribution.rs`, `interrupted_generation.rs`, `interrupted_rendering.rs`, `interrupted_snapshot_acquisition.rs`, `interrupted_validation.rs`, `missed_schedule_recovery.rs`, `orphan_artifact_reconciliation.rs`, `partial_report_recovery.rs`, `recovery_context.rs`, `recovery_evidence.rs`, `recovery_plan.rs`, `recovery_verification.rs`, `uncertain_delivery.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
approved source events and immutable snapshots
   ↓
Src Recovery interface composition
   ↓
consistent reporting projection, resume and replay
~~~

# Scalability

No semantic limit is imposed on eligible recovery module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `OutcomeUnknown`, `SourceGap`, `StaleSnapshot`, `AuthorityRevoked`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `OperationId`, `Scope`, `SnapshotId`, `OwnerSequence`, `Fence`, `Watermark`, `Cursor`, `CommitOrDeliveryReceipt`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. Duplicate event 7 updates once. Event 9 before 8 is incomplete, not a committed watermark of 9. An already issued report does not change after repair. For this module, compare closure over `interrupted_composition.rs`, `interrupted_distribution.rs`, `interrupted_generation.rs`, `interrupted_rendering.rs`, `interrupted_snapshot_acquisition.rs`, `interrupted_validation.rs`, `missed_schedule_recovery.rs`, `orphan_artifact_reconciliation.rs`, `partial_report_recovery.rs`, `recovery_context.rs`, `recovery_evidence.rs`, `recovery_plan.rs`, `recovery_verification.rs`, `uncertain_delivery.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.

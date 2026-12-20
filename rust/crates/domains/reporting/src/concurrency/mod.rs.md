<!-- Src Concurrency composition boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns the src concurrency module surface and declared child composition, including `conflict_classification.rs`, `definition_revision_guard.rs`, `distribution_identity_guard.rs`, `duplicate_execution_guard.rs`, `expected_version.rs`, `operation_identity.rs`, `publication_revision_guard.rs`, `reconciliation_binding.rs`, `report_generation_guard.rs`, `schedule_occurrence_guard.rs`, `snapshot_consistency_guard.rs`, `subscription_revision_guard.rs`, `template_revision_guard.rs`. The pinned owner design declares `src/concurrency/mod.rs` at line 2657.

# Does not own

This file does not own reinterpreting child records, system-wide authority, or external effects on import.

# Invariants

Treat events as input, not audit or execution receipt. Deduplicate by owner+event ID and qualify gap-free watermark. Use cooperative cancellation and resolve lost receipts by original operation; restore does not reactivate writer or recipient permission. Expose only declared child interfaces: `conflict_classification.rs`, `definition_revision_guard.rs`, `distribution_identity_guard.rs`, `duplicate_execution_guard.rs`, `expected_version.rs`, `operation_identity.rs`, `publication_revision_guard.rs`, `reconciliation_binding.rs`, `report_generation_guard.rs`, `schedule_occurrence_guard.rs`, `snapshot_consistency_guard.rs`, `subscription_revision_guard.rs`, `template_revision_guard.rs`. Import does not render, publish, transmit or grant access. Keep the previously verified interfaces `conflict_classification.rs`, `definition_revision_guard.rs`, `distribution_identity_guard.rs`, `duplicate_execution_guard.rs`, `expected_version.rs`, `operation_identity.rs`, `publication_revision_guard.rs`, `reconciliation_binding.rs`, `report_generation_guard.rs`, `schedule_occurrence_guard.rs`, `snapshot_consistency_guard.rs`, `subscription_revision_guard.rs`, `template_revision_guard.rs` in their declared ownership scopes. Composition does not itself apply a business effect.

# Integration

~~~text
approved source events and immutable snapshots
   ↓
Src Concurrency composition boundary
   ↓
consistent reporting projection, resume and replay
~~~

# Scalability

No semantic limit is imposed on eligible concurrency module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `OutcomeUnknown`, `SourceGap`, `StaleSnapshot`, `AuthorityRevoked`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `OperationId`, `Scope`, `SnapshotId`, `OwnerSequence`, `Fence`, `Watermark`, `Cursor`, `CommitOrDeliveryReceipt`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. Duplicate event 7 updates once. Event 9 before 8 is incomplete, not a committed watermark of 9. An already issued report does not change after repair. Exercise the composition with the verified neighboring interfaces `conflict_classification.rs`, `definition_revision_guard.rs`, `distribution_identity_guard.rs`, `duplicate_execution_guard.rs`, `expected_version.rs`, `operation_identity.rs`, `publication_revision_guard.rs`, `reconciliation_binding.rs`, `report_generation_guard.rs`, `schedule_occurrence_guard.rs`, `snapshot_consistency_guard.rs`, `subscription_revision_guard.rs`, `template_revision_guard.rs`. Omit one required child from the synthetic manifest to verify explicit incomplete composition; the remaining children must preserve their own contracts and no external effect occurs.

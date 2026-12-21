<!-- Src Recovery interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `interrupted_projection.rs`, `interrupted_query.rs`, `projection_rebuild.rs`, `reconciliation_recovery.rs`, `recovery_report.rs`, `snapshot_recovery.rs`. The pinned owner design declares `src/recovery/mod.rs` at line 3266.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Events are idempotent by owner and original ID. Replay cannot change a completed snapshot. Use explicit revision, consistent watermark, separate provisional offline results and independently qualified commit; never assume transport acknowledgement equals completion. Expose these mapped children: `cache_recovery.rs`, `checkpoint_recovery.rs`, `interrupted_calculation.rs`, `interrupted_import.rs`, `interrupted_projection.rs`, `interrupted_query.rs`, `projection_rebuild.rs`, `quarantine.rs`, `reconciliation_recovery.rs`, `recovery_context.rs`, `recovery_report.rs`, `snapshot_recovery.rs`. Module import does not execute work. Verify the declared composition of these previously qualified child contracts: `interrupted_projection.rs`, `interrupted_query.rs`, `projection_rebuild.rs`, `reconciliation_recovery.rs`, `recovery_report.rs`, `snapshot_recovery.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
qualified owner events and pinned snapshots
   ↓
Src Recovery interface composition
   ↓
deterministic projections and recoverable readers
~~~

# Scalability

No semantic limit is imposed on eligible recovery module surface inputs. Use explicit operational budgets, bounded reductions and scope-pinned continuation rather than silently truncating rows or results.

# Determinism

Pin authorized scope, exact input snapshots, method, source time basis and declared ordering. Fix ties by stable IDs; changes after the cutoff cannot change a previously qualified result.

# Resource safety

Use safe Rust, bounded memory/CPU/I/O, cooperative cancellation and checked exact amounts through owners. Keep protected evidence outside diagnostics and never turn a query into a source write.

# Errors

Return `OutcomeUnknown`, `VersionConflict`, `WatermarkIncomplete`, `AuthorityRevoked`, `BudgetExceeded` where applicable. Never treat missing, partial, skipped, empty and verified zero as interchangeable.

# Serialization

Version `OperationId`, `Scope`, `SourceSequence`, `ExpectedRevision`, `Watermark`, `SnapshotId`, `Completeness`, `CommitReceipt`. Preserve explicit units, currency, exact amount and original evidence where applicable. Use separately typed observed, assumed, predicted and derived values.

# Testing

**Proposed; NotRun.** NotRun. Receive event 7 twice and 9 before 8. Apply 7 once, mark gap, and do not advance complete coverage to 9 until 8 is resolved; an older issued snapshot remains unchanged. For this module, compare closure over `interrupted_projection.rs`, `interrupted_query.rs`, `projection_rebuild.rs`, `reconciliation_recovery.rs`, `recovery_report.rs`, `snapshot_recovery.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.

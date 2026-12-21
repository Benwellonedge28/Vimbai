<!-- Src Offline interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `local_benchmark_snapshot.rs`, `local_dataset_snapshot.rs`, `local_forecast.rs`, `local_metric_registry.rs`, `offline_reconciliation.rs`, `offline_result.rs`, `stale_external_data.rs`. The pinned owner design declares `src/offline/mod.rs` at line 3209.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Events are idempotent by owner and original ID. Replay cannot change a completed snapshot. Use explicit revision, consistent watermark, separate provisional offline results and independently qualified commit; never assume transport acknowledgement equals completion. Expose these mapped children: `deferred_analysis.rs`, `local_analysis.rs`, `local_benchmark_snapshot.rs`, `local_dataset_snapshot.rs`, `local_forecast.rs`, `local_metric_registry.rs`, `local_scorecard.rs`, `offline_capabilities.rs`, `offline_context.rs`, `offline_reconciliation.rs`, `offline_result.rs`, `stale_external_data.rs`. Module import does not execute work. Verify the declared composition of these previously qualified child contracts: `local_benchmark_snapshot.rs`, `local_dataset_snapshot.rs`, `local_forecast.rs`, `local_metric_registry.rs`, `offline_reconciliation.rs`, `offline_result.rs`, `stale_external_data.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
qualified owner events and pinned snapshots
   ↓
Src Offline interface composition
   ↓
deterministic projections and recoverable readers
~~~

# Scalability

No semantic limit is imposed on eligible offline module surface inputs. Use explicit operational budgets, bounded reductions and scope-pinned continuation rather than silently truncating rows or results.

# Determinism

Pin authorized scope, exact input snapshots, method, source time basis and declared ordering. Fix ties by stable IDs; changes after the cutoff cannot change a previously qualified result.

# Resource safety

Use safe Rust, bounded memory/CPU/I/O, cooperative cancellation and checked exact amounts through owners. Keep protected evidence outside diagnostics and never turn a query into a source write.

# Errors

Return `OutcomeUnknown`, `VersionConflict`, `WatermarkIncomplete`, `AuthorityRevoked`, `BudgetExceeded` where applicable. Never treat missing, partial, skipped, empty and verified zero as interchangeable.

# Serialization

Version `OperationId`, `Scope`, `SourceSequence`, `ExpectedRevision`, `Watermark`, `SnapshotId`, `Completeness`, `CommitReceipt`. Preserve explicit units, currency, exact amount and original evidence where applicable. Use separately typed observed, assumed, predicted and derived values.

# Testing

**Proposed; NotRun.** NotRun. Receive event 7 twice and 9 before 8. Apply 7 once, mark gap, and do not advance complete coverage to 9 until 8 is resolved; an older issued snapshot remains unchanged. For this module, compare closure over `local_benchmark_snapshot.rs`, `local_dataset_snapshot.rs`, `local_forecast.rs`, `local_metric_registry.rs`, `offline_reconciliation.rs`, `offline_result.rs`, `stale_external_data.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.

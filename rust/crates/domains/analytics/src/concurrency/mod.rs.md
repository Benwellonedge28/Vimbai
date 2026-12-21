<!-- Src Concurrency composition boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns the src concurrency module surface and declared child composition, including `benchmark_revision_conflict.rs`, `concurrent_projection_update.rs`, `expected_revision.rs`, `metric_revision_conflict.rs`, `retry_classification.rs`, `snapshot_consistency.rs`. The pinned owner design declares `src/concurrency/mod.rs` at line 3134.

# Does not own

This file does not own reinterpreting child records, system-wide authority, or external effects on import.

# Invariants

Events are idempotent by owner and original ID. Replay cannot change a completed snapshot. Use explicit revision, consistent watermark, separate provisional offline results and independently qualified commit; never assume transport acknowledgement equals completion. Expose these mapped children: `benchmark_revision_conflict.rs`, `concurrency_context.rs`, `concurrent_projection_update.rs`, `duplicate_calculation.rs`, `expected_revision.rs`, `idempotency_contract.rs`, `metric_revision_conflict.rs`, `operation_ordering.rs`, `retry_classification.rs`, `snapshot_consistency.rs`. Module import does not execute work. Keep the previously verified interfaces `benchmark_revision_conflict.rs`, `concurrent_projection_update.rs`, `expected_revision.rs`, `metric_revision_conflict.rs`, `retry_classification.rs`, `snapshot_consistency.rs` in their declared ownership scopes. Composition does not itself apply a business effect.

# Integration

~~~text
qualified owner events and pinned snapshots
   ↓
Src Concurrency composition boundary
   ↓
deterministic projections and recoverable readers
~~~

# Scalability

No semantic limit is imposed on eligible concurrency module surface inputs. Use explicit operational budgets, bounded reductions and scope-pinned continuation rather than silently truncating rows or results.

# Determinism

Pin authorized scope, exact input snapshots, method, source time basis and declared ordering. Fix ties by stable IDs; changes after the cutoff cannot change a previously qualified result.

# Resource safety

Use safe Rust, bounded memory/CPU/I/O, cooperative cancellation and checked exact amounts through owners. Keep protected evidence outside diagnostics and never turn a query into a source write.

# Errors

Return `OutcomeUnknown`, `VersionConflict`, `WatermarkIncomplete`, `AuthorityRevoked`, `BudgetExceeded` where applicable. Never treat missing, partial, skipped, empty and verified zero as interchangeable.

# Serialization

Version `OperationId`, `Scope`, `SourceSequence`, `ExpectedRevision`, `Watermark`, `SnapshotId`, `Completeness`, `CommitReceipt`. Preserve explicit units, currency, exact amount and original evidence where applicable. Use separately typed observed, assumed, predicted and derived values.

# Testing

**Proposed; NotRun.** NotRun. Receive event 7 twice and 9 before 8. Apply 7 once, mark gap, and do not advance complete coverage to 9 until 8 is resolved; an older issued snapshot remains unchanged. Exercise the composition with the verified neighboring interfaces `benchmark_revision_conflict.rs`, `concurrent_projection_update.rs`, `expected_revision.rs`, `metric_revision_conflict.rs`, `retry_classification.rs`, `snapshot_consistency.rs`. Omit one required child from the synthetic manifest to verify explicit incomplete composition; the remaining children must preserve their own contracts and no external effect occurs.

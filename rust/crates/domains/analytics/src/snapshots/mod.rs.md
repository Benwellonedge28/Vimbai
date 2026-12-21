<!-- Src Snapshots module boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns composition of the named snapshots module interfaces, including `snapshot.rs`, `snapshot_boundary.rs`, `snapshot_comparison.rs`, `snapshot_completeness.rs`, `snapshot_definition.rs`, `snapshot_freshness.rs`, `snapshot_id.rs`, `snapshot_invalidation.rs`, `snapshot_manifest.rs`, `snapshot_reconstruction.rs`, `snapshot_revision.rs`, `snapshot_verification.rs`, `source_watermark.rs`. The pinned owner design declares `src/snapshots/mod.rs` at line 951.

# Does not own

This file does not own another crate’s authority, runtime effects from module import, or implementation of its child modules.

# Invariants

Events are idempotent by owner and original ID. Replay cannot change a completed snapshot. Use explicit revision, consistent watermark, separate provisional offline results and independently qualified commit; never assume transport acknowledgement equals completion. Expose these mapped children: `snapshot.rs`, `snapshot_boundary.rs`, `snapshot_comparison.rs`, `snapshot_completeness.rs`, `snapshot_definition.rs`, `snapshot_freshness.rs`, `snapshot_id.rs`, `snapshot_invalidation.rs`, `snapshot_manifest.rs`, `snapshot_reconstruction.rs`, `snapshot_revision.rs`, `snapshot_verification.rs`, `source_watermark.rs`. Module import does not execute work. Expose each previously verified child interface only in its declared role: `snapshot.rs`, `snapshot_boundary.rs`, `snapshot_comparison.rs`, `snapshot_completeness.rs`, `snapshot_definition.rs`, `snapshot_freshness.rs`, `snapshot_id.rs`, `snapshot_invalidation.rs`, `snapshot_manifest.rs`, `snapshot_reconstruction.rs`, `snapshot_revision.rs`, `snapshot_verification.rs`, `source_watermark.rs`. Importing the group dispatches no work.

# Integration

~~~text
qualified owner events and pinned snapshots
   ↓
Src Snapshots module boundary
   ↓
deterministic projections and recoverable readers
~~~

# Scalability

No semantic limit is imposed on eligible snapshots module surface inputs. Use explicit operational budgets, bounded reductions and scope-pinned continuation rather than silently truncating rows or results.

# Determinism

Pin authorized scope, exact input snapshots, method, source time basis and declared ordering. Fix ties by stable IDs; changes after the cutoff cannot change a previously qualified result.

# Resource safety

Use safe Rust, bounded memory/CPU/I/O, cooperative cancellation and checked exact amounts through owners. Keep protected evidence outside diagnostics and never turn a query into a source write.

# Errors

Return `OutcomeUnknown`, `VersionConflict`, `WatermarkIncomplete`, `AuthorityRevoked`, `BudgetExceeded` where applicable. Never treat missing, partial, skipped, empty and verified zero as interchangeable.

# Serialization

Version `OperationId`, `Scope`, `SourceSequence`, `ExpectedRevision`, `Watermark`, `SnapshotId`, `Completeness`, `CommitReceipt`. Preserve explicit units, currency, exact amount and original evidence where applicable. Use separately typed observed, assumed, predicted and derived values.

# Testing

**Proposed; NotRun.** NotRun. Receive event 7 twice and 9 before 8. Apply 7 once, mark gap, and do not advance complete coverage to 9 until 8 is resolved; an older issued snapshot remains unchanged. In a synthetic composition fixture, import each previously qualified child (`snapshot.rs`, `snapshot_boundary.rs`, `snapshot_comparison.rs`, `snapshot_completeness.rs`, `snapshot_definition.rs`, `snapshot_freshness.rs`, `snapshot_id.rs`, `snapshot_invalidation.rs`, `snapshot_manifest.rs`, `snapshot_reconstruction.rs`, `snapshot_revision.rs`, `snapshot_verification.rs`, `source_watermark.rs`) from the owner module and compare its typed scope with the declared evidence. A child missing or from an incompatible scope must not silently reappear via a sibling export. Observe no service calls or owner writes when importing this module.

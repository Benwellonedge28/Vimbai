<!-- Interrupted Projection; planned design only, no implementation claimed. -->

# Ownership

This file owns the interrupted projection fixture for Analytics `tests/recovery`. Planned target `tests/recovery/interrupted_projection.rs` appears in the [pinned master](../../ANALYTICS-DESIGN.md) at source line 3816. The pinned owner design declares `tests/recovery/interrupted_projection.rs` at line 3816.

# Does not own

This file does not own authoritative data mutations, Accounting treatment, Ledger postings, payment or settlement, access grants, report issue state, or reusable mathematics owned by Common, Calculations, Statistics, Actuarial or Valuation.

# Invariants

Events are idempotent by owner and original ID. Replay cannot change a completed snapshot. Use explicit revision, consistent watermark, separate provisional offline results and independently qualified commit; never assume transport acknowledgement equals completion. Use scoped synthetic fixtures for interrupted projection; record authorized query, complete baseline, exact expected value and a negative case. Assertions must distinguish NotRun, Empty, Partial and verified zero where relevant.

# Integration

~~~text
qualified owner events and pinned snapshots
   ↓
Interrupted Projection
   ↓
deterministic projections and recoverable readers
~~~

# Scalability

No semantic limit is imposed on eligible interrupted projection inputs. Use explicit operational budgets, bounded reductions and scope-pinned continuation rather than silently truncating rows or results.

# Determinism

Pin authorized scope, exact input snapshots, method, source time basis and declared ordering. Fix ties by stable IDs; changes after the cutoff cannot change a previously qualified result.

# Resource safety

Use safe Rust, bounded memory/CPU/I/O, cooperative cancellation and checked exact amounts through owners. Keep protected evidence outside diagnostics and never turn a query into a source write.

# Errors

Return `OutcomeUnknown`, `VersionConflict`, `WatermarkIncomplete`, `AuthorityRevoked`, `BudgetExceeded` where applicable. Never treat missing, partial, skipped, empty and verified zero as interchangeable.

# Serialization

Version `OperationId`, `Scope`, `SourceSequence`, `ExpectedRevision`, `Watermark`, `SnapshotId`, `Completeness`, `CommitReceipt`. Preserve explicit units, currency, exact amount and original evidence where applicable. Use separately typed observed, assumed, predicted and derived values.

# Testing

**Proposed; NotRun.** NotRun. Receive event 7 twice and 9 before 8. Apply 7 once, mark gap, and do not advance complete coverage to 9 until 8 is resolved; an older issued snapshot remains unchanged. For the interrupted projection boundary, assert the named invariant without changing owner state; record missing coverage separately.

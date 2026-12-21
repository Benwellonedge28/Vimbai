<!-- Local Benchmark evidence boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns the local benchmark fixture for Analytics `tests/offline`. Planned target `tests/offline/local_benchmark.rs` appears in the [pinned master](../../ANALYTICS-DESIGN.md) at source line 3810. The pinned owner design declares `tests/offline/local_benchmark.rs` at line 3810.

# Does not own

This file does not own authoritative data mutations, Accounting treatment, Ledger postings, payment or settlement, access grants, report issue state, or reusable mathematics owned by Common, Calculations, Statistics, Actuarial or Valuation.

# Invariants

Events are idempotent by owner and original ID. Replay cannot change a completed snapshot. Use explicit revision, consistent watermark, separate provisional offline results and independently qualified commit; never assume transport acknowledgement equals completion. Use scoped synthetic fixtures for local benchmark; record authorized query, complete baseline, exact expected value and a negative case. Assertions must distinguish NotRun, Empty, Partial and verified zero where relevant.

# Integration

~~~text
qualified owner events and pinned snapshots
   ↓
Local Benchmark evidence boundary
   ↓
deterministic projections and recoverable readers
~~~

# Scalability

No semantic limit is imposed on eligible local benchmark inputs. Use explicit operational budgets, bounded reductions and scope-pinned continuation rather than silently truncating rows or results.

# Determinism

Pin authorized scope, exact input snapshots, method, source time basis and declared ordering. Fix ties by stable IDs; changes after the cutoff cannot change a previously qualified result.

# Resource safety

Use safe Rust, bounded memory/CPU/I/O, cooperative cancellation and checked exact amounts through owners. Keep protected evidence outside diagnostics and never turn a query into a source write.

# Errors

Return `OutcomeUnknown`, `VersionConflict`, `WatermarkIncomplete`, `AuthorityRevoked`, `BudgetExceeded` where applicable. Never treat missing, partial, skipped, empty and verified zero as interchangeable.

# Serialization

Version `OperationId`, `Scope`, `SourceSequence`, `ExpectedRevision`, `Watermark`, `SnapshotId`, `Completeness`, `CommitReceipt`. Preserve explicit units, currency, exact amount and original evidence where applicable. Use separately typed observed, assumed, predicted and derived values.

# Testing

**Proposed; NotRun.** **NotRun.** Receive event 7 twice and 9 before 8. Apply 7 once, mark gap, and do not advance complete coverage to 9 until 8 is resolved; an older issued snapshot remains unchanged. At the local benchmark boundary, make the original observation incomplete while retaining the prior qualified record. Verify the declared invariant explicitly: Use scoped synthetic fixtures for local benchmark; record authorized query, complete baseline, exact expected value and a negative case. Compare the independent source result, not an inferred write.

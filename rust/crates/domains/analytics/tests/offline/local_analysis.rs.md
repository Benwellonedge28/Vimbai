# Ownership

This file owns the local analysis fixture for Analytics `tests/offline`. Planned target `tests/offline/local_analysis.rs` appears in the [pinned master](../../ANALYTICS-DESIGN.md) at pinned source line 3809.

# Does not own

This file does not own authoritative data mutations, Accounting treatment, Ledger postings, payment or settlement, access grants, report issue state, or reusable mathematics owned by Common, Calculations, Statistics, Actuarial or Valuation.

# Invariants

Events are idempotent by owner and original ID. Replay cannot change a completed snapshot. Use explicit revision, consistent watermark, separate provisional offline results and independently qualified commit; never assume transport acknowledgement equals completion. Use scoped synthetic fixtures for local analysis; record authorized query, complete baseline, exact expected value and a negative case. Assertions must distinguish NotRun, Empty, Partial and verified zero where relevant.

Offline fixture distinguishes locally known rows and authoritative synced coverage, especially when numeric totals happen to match.

# Integration

```text
qualified owner events and pinned snapshots
   ↓
local analysis
   ↓
deterministic projections and recoverable readers
```

Read only qualified evidence, retain original owner references, and return a result whose completeness and limitations can be checked by the consumer.

# Scalability

No semantic limit is imposed on eligible local analysis inputs. Use explicit operational budgets, bounded reductions and scope-pinned continuation rather than silently truncating rows or results.

# Determinism

Pin authorized scope, exact input snapshots, method, source time basis and declared ordering. Fix ties by stable IDs; changes after the cutoff cannot change a previously qualified result.

# Resource safety

Use safe Rust, bounded memory/CPU/I/O, cooperative cancellation and checked exact amounts through owners. Keep protected evidence outside diagnostics and never turn a query into a source write.

# Errors

Return `OutcomeUnknown`, `VersionConflict`, `WatermarkIncomplete`, `AuthorityRevoked`, `BudgetExceeded` where applicable. Never treat missing, partial, skipped, empty and verified zero as interchangeable.

# Serialization

Version `OperationId`, `Scope`, `SourceSequence`, `ExpectedRevision`, `Watermark`, `SnapshotId`, `Completeness`, `CommitReceipt`. Preserve explicit units, currency, exact amount and original evidence where applicable. Use separately typed observed, assumed, predicted and derived values.

# Testing

File-specific proposed acceptance (NotRun): Local two rows give USD10 with unknown remote third. Show USD10 provisional; after reconnection and verification of remote explicit zero, show same amount with a distinct qualified coverage state.

Original acceptance context: Apply [P](../../ANALYTICS-ACCEPTANCE-151.md#p) and the named invariant. Compare exact scoped values, independent evidence and completeness status; **NotRun** for this planned target.

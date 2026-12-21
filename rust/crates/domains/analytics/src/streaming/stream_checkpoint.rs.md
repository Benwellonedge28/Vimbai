# Ownership

This file owns the stream checkpoint contract for Analytics `streaming`. Planned target `src/streaming/stream_checkpoint.rs` appears in the [pinned master](../../ANALYTICS-DESIGN.md) at pinned source line 3077.

# Does not own

This file does not own authoritative data mutations, Accounting treatment, Ledger postings, payment or settlement, access grants, report issue state, or reusable mathematics owned by Common, Calculations, Statistics, Actuarial or Valuation.

# Invariants

Events are idempotent by owner and original ID. Replay cannot change a completed snapshot. Use explicit revision, consistent watermark, separate provisional offline results and independently qualified commit; never assume transport acknowledgement equals completion. For stream checkpoint, resolve original scoped operation and expected source revision before applying work. Incomplete or unknown is not a published result.

Checkpoint identity includes stream revision, sorted scope and confirmed final position processed; capacity stop cannot advance beyond committed processing.

# Integration

```text
qualified owner events and pinned snapshots
   ↓
stream checkpoint
   ↓
deterministic projections and recoverable readers
```

Read only qualified evidence, retain original owner references, and return a result whose completeness and limitations can be checked by the consumer.

# Scalability

No semantic limit is imposed on eligible stream checkpoint inputs. Use explicit operational budgets, bounded reductions and scope-pinned continuation rather than silently truncating rows or results.

# Determinism

Pin authorized scope, exact input snapshots, method, source time basis and declared ordering. Fix ties by stable IDs; changes after the cutoff cannot change a previously qualified result.

# Resource safety

Use safe Rust, bounded memory/CPU/I/O, cooperative cancellation and checked exact amounts through owners. Keep protected evidence outside diagnostics and never turn a query into a source write.

# Errors

Return `OutcomeUnknown`, `VersionConflict`, `WatermarkIncomplete`, `AuthorityRevoked`, `BudgetExceeded` where applicable. Never treat missing, partial, skipped, empty and verified zero as interchangeable.

# Serialization

Version `OperationId`, `Scope`, `SourceSequence`, `ExpectedRevision`, `Watermark`, `SnapshotId`, `Completeness`, `CommitReceipt`. Preserve explicit units, currency, exact amount and original evidence where applicable. Use separately typed observed, assumed, predicted and derived values.

# Testing

File-specific proposed acceptance (NotRun): Receive records at positions 1–3 but process only 1–2 before pause. Checkpoint remains 2 and resume position 3 exactly once.

Original acceptance context: Apply [P](../../ANALYTICS-ACCEPTANCE-151.md#p) and the named invariant. Compare exact scoped values, independent evidence and completeness status; **NotRun** for this planned target.

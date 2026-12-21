# Ownership

This file owns the quarantine contract for Analytics `recovery`. Planned target `src/recovery/quarantine.rs` appears in the [pinned master](../../ANALYTICS-DESIGN.md) at pinned source line 3277.

# Does not own

This file does not own authoritative data mutations, Accounting treatment, Ledger postings, payment or settlement, access grants, report issue state, or reusable mathematics owned by Common, Calculations, Statistics, Actuarial or Valuation.

# Invariants

Events are idempotent by owner and original ID. Replay cannot change a completed snapshot. Use explicit revision, consistent watermark, separate provisional offline results and independently qualified commit; never assume transport acknowledgement equals completion. Keep quarantine attached to the exact qualified recovery record. Preserve its declared source, time basis and whether it is observed, assumed, derived or unavailable.

Record invalid or disputed analytical inputs by explicit quarantine identity and exclude them from approved aggregate output without destroying evidence.

# Integration

```text
qualified owner events and pinned snapshots
   ↓
quarantine
   ↓
deterministic projections and recoverable readers
```

Read only qualified evidence, retain original owner references, and return a result whose completeness and limitations can be checked by the consumer.

# Scalability

No semantic limit is imposed on eligible quarantine inputs. Use explicit operational budgets, bounded reductions and scope-pinned continuation rather than silently truncating rows or results.

# Determinism

Pin authorized scope, exact input snapshots, method, source time basis and declared ordering. Fix ties by stable IDs; changes after the cutoff cannot change a previously qualified result.

# Resource safety

Use safe Rust, bounded memory/CPU/I/O, cooperative cancellation and checked exact amounts through owners. Keep protected evidence outside diagnostics and never turn a query into a source write.

# Errors

Return `OutcomeUnknown`, `VersionConflict`, `WatermarkIncomplete`, `AuthorityRevoked`, `BudgetExceeded` where applicable. Never treat missing, partial, skipped, empty and verified zero as interchangeable.

# Serialization

Version `OperationId`, `Scope`, `SourceSequence`, `ExpectedRevision`, `Watermark`, `SnapshotId`, `Completeness`, `CommitReceipt`. Preserve explicit units, currency, exact amount and original evidence where applicable. Use separately typed observed, assumed, predicted and derived values.

# Testing

File-specific proposed acceptance (NotRun): Quarantine one invalid USD amount while two other rows remain eligible. The report shows coverage loss and the quarantine reference, not a successful complete sum.

Original acceptance context: Apply [P](../../ANALYTICS-ACCEPTANCE-151.md#p) and the named invariant. Compare exact scoped values, independent evidence and completeness status; **NotRun** for this planned target.

# Ownership

This file owns the replication lag contract for Events `distributed/replication`. The planned target `src/distributed/replication/replication_lag.rs` appears in the [pinned master](../../../PLATFORM-EVENTS-DESIGN.md) at source line 2039.

# Does not own

This file does not own source business mutations, Accounting recognition, Ledger commitment, settlement, identity grants or the independent consumer effect. Transport evidence cannot change those states.

# Invariants

Bound native concurrency with policy-driven capacity, structured cancellation and scoped fences. Offline writes and replica catch-up stay provisional until authority is requalified. Recovery reconciles original operations without inventing completion or discarding prior evidence. Carry replication lag with the exact qualified distributed / replication record. Do not infer another scope, source revision or owner outcome.

A reported replica lag records measurement scope and instant rather than proving history completeness.

# Integration

```text
original scoped operations and qualified snapshots
   ↓
replication lag
   ↓
recoverable event coordination
```

Preserve original scoped operation intent and qualified evidence; accepted delivery, durable source mutation, reader observation and downstream application are different.

# Scalability

No semantic limit is imposed on eligible replication lag work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `StaleFence`, `ResumeBlocked`, `BudgetExceeded`, `OutcomeUnknown`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `OperationId`, `Scope`, `Partition`, `Fence`, `Checkpoint`, `ResourceBudget`, `PayloadRevision`, `Outcome`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Replica R reports lag of two offsets at T; when the reference advances without new measurement, lag becomes stale instead of zero.

Apply [F](../../../EVENTS-ACCEPTANCE-156.md#f) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.

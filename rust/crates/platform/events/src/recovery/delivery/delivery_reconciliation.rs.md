<!-- Delivery Reconciliation; planned design only, no implementation claimed. -->

# Ownership

This file owns the delivery reconciliation contract for Events `recovery/delivery`. The pinned owner design declares `src/recovery/delivery/delivery_reconciliation.rs` at line 2189.

# Does not own

This file does not own source business mutations, Accounting recognition, Ledger commitment, settlement, identity grants or the independent consumer effect. Transport evidence cannot change those states.

# Invariants

Bound native concurrency with policy-driven capacity, structured cancellation and scoped fences. Offline writes and replica catch-up stay provisional until authority is requalified. Recovery reconciles original operations without inventing completion or discarding prior evidence. Keep delivery reconciliation pinned to authorized edition, recipient scope and original operation. Record ordered attempts without deriving accepted delivery from addressing, dispatch or a generic receipt.

# Integration

~~~text
original scoped operations and qualified snapshots
   ↓
Delivery Reconciliation
   ↓
recoverable event coordination
~~~

# Scalability

No semantic limit is imposed on eligible delivery reconciliation work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `StaleFence`, `ResumeBlocked`, `BudgetExceeded`, `OutcomeUnknown`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `OperationId`, `Scope`, `Partition`, `Fence`, `Checkpoint`, `ResourceBudget`, `PayloadRevision`, `Outcome`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. Cancel after durable dispatch intent but before receiving an attempt result. Resume only under the current writer fence and original identity; disallow duplicate sends and report unverifiable delivery as unknown. For the delivery reconciliation boundary, assert the named invariant without changing owner state; record missing coverage separately.

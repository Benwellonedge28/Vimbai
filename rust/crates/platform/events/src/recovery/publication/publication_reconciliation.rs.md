<!-- Publication Reconciliation evidence shape; planned design only, no implementation claimed. -->

# Ownership

This file owns the publication reconciliation contract for Events `recovery/publication`. The pinned owner design declares `src/recovery/publication/publication_reconciliation.rs` at line 2182.

# Does not own

This file does not own source business mutations, Accounting recognition, Ledger commitment, settlement, identity grants or the independent consumer effect. Transport evidence cannot change those states.

# Invariants

Bound native concurrency with policy-driven capacity, structured cancellation and scoped fences. Offline writes and replica catch-up stay provisional until authority is requalified. Recovery reconciles original operations without inventing completion or discarding prior evidence. Qualify publication reconciliation against current authority for the exact audience and artifact edition. A stale grant or review cannot authorize a new effect.

# Integration

~~~text
original scoped operations and qualified snapshots
   ↓
Publication Reconciliation evidence shape
   ↓
recoverable event coordination
~~~

# Scalability

No semantic limit is imposed on eligible publication reconciliation work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `StaleFence`, `ResumeBlocked`, `BudgetExceeded`, `OutcomeUnknown`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `OperationId`, `Scope`, `Partition`, `Fence`, `Checkpoint`, `ResourceBudget`, `PayloadRevision`, `Outcome`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. Cancel after durable dispatch intent but before receiving an attempt result. Resume only under the current writer fence and original identity; disallow duplicate sends and report unverifiable delivery as unknown. Independently at this leaf, exercise the declared output fields: At Scope A, page over three synthetic records in stable order with a two-row budget and a Checkpoint. Reuse the marker for scope B and require an incompatible marker response without emitting a row. Observe no owner write.

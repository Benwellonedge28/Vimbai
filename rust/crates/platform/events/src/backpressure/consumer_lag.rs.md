<!-- Consumer Lag evidence boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns the consumer lag contract for Events `backpressure`. The pinned owner design declares `src/backpressure/consumer_lag.rs` at line 1675.

# Does not own

This file does not own source business mutations, Accounting recognition, Ledger commitment, settlement, identity grants or the independent consumer effect. Transport evidence cannot change those states.

# Invariants

Bound native concurrency with policy-driven capacity, structured cancellation and scoped fences. Offline writes and replica catch-up stay provisional until authority is requalified. Recovery reconciles original operations without inventing completion or discarding prior evidence. Carry consumer lag with the exact qualified backpressure record. Do not infer another scope, source revision or owner outcome.

# Integration

~~~text
original scoped operations and qualified snapshots
   ↓
Consumer Lag evidence boundary
   ↓
recoverable event coordination
~~~

# Scalability

No semantic limit is imposed on eligible consumer lag work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `StaleFence`, `ResumeBlocked`, `BudgetExceeded`, `OutcomeUnknown`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `OperationId`, `Scope`, `Partition`, `Fence`, `Checkpoint`, `ResourceBudget`, `PayloadRevision`, `Outcome`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. Cancel after durable dispatch intent but before receiving an attempt result. Resume only under the current writer fence and original identity; disallow duplicate sends and report unverifiable delivery as unknown. Proposed file-specific synthetic fixture: Partition P has last produced sequence 12 and verified applied cut 9. Report lag 3; if Q has no applied cut, report unknown not zero.

<!-- Consumer workload scoped evidence; planned design only, no implementation claimed. -->

# Ownership

This file owns the consumer workload contract for Events `workloads`. The pinned owner design declares `src/workloads/consumer_workload.rs` at line 2624.

# Does not own

This file does not own provider actions, financial effects, delivery claims, or application mutations.

# Invariants

Bound native concurrency with policy-driven capacity, structured cancellation and scoped fences. Offline writes and replica catch-up stay provisional until authority is requalified. Recovery reconciles original operations without inventing completion or discarding prior evidence. Carry consumer workload with the exact qualified workloads record. Do not infer another scope, source revision or owner outcome.

# Integration

~~~text
original scoped operations and qualified snapshots
   ↓
Consumer workload scoped evidence
   ↓
recoverable event coordination
~~~

# Scalability

No semantic limit is imposed on eligible consumer workload work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `StaleFence`, `ResumeBlocked`, `BudgetExceeded`, `OutcomeUnknown`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `OperationId`, `Scope`, `Partition`, `Fence`, `Checkpoint`, `ResourceBudget`, `PayloadRevision`, `Outcome`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** Budget two over five local records produces continuation for the remainder; not owner-applied proof.

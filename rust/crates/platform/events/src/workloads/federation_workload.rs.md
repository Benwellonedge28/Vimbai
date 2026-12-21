<!-- Workloads / federation workload; planned design only, no implementation claimed. -->

# Ownership

This file owns the federation workload contract for Events `workloads`. The planned target `src/workloads/federation_workload.rs` appears in the [pinned master](../../PLATFORM-EVENTS-DESIGN.md) at source line 2628.

# Does not own

This file does not own source business mutations, Accounting recognition, Ledger commitment, settlement, identity grants or the independent consumer effect. Transport evidence cannot change those states. No protected effect is executed here.

# Invariants

Bound native concurrency with policy-driven capacity, structured cancellation and scoped fences. Offline writes and replica catch-up stay provisional until authority is requalified. Recovery reconciles original operations without inventing completion or discarding prior evidence. Carry federation workload with the exact qualified workloads record. Do not infer another scope, source revision or owner outcome. This is local history or status metadata only. Nothing here sends, routes, applies a downstream effect, or proves independent business acceptance.

# Integration

~~~text
original scoped operations and qualified snapshots
   ↓
Workloads / federation workload
   ↓
recoverable event coordination
~~~

# Scalability

No semantic limit is imposed on eligible federation workload work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `StaleFence`, `ResumeBlocked`, `BudgetExceeded`, `OutcomeUnknown`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `OperationId`, `Scope`, `Partition`, `Fence`, `Checkpoint`, `ResourceBudget`, `PayloadRevision`, `Outcome`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** At src/workloads/federation_workload.rs, use an isolated fixture for this contract: Carry federation workload with the exact qualified workloads record. Keep the display amount while varying the exact unit, currency or commercial version applicable to this file; reject unintended coercion and leave prior scope unchanged.

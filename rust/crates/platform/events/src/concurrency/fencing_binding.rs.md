<!-- Concurrency / fencing binding; planned design only, no implementation claimed. -->

# Ownership

This file owns the fencing binding contract for Events `concurrency`. The planned target `src/concurrency/fencing_binding.rs` appears in the [pinned master](../../PLATFORM-EVENTS-DESIGN.md) at source line 1955.

# Does not own

This file does not own source business mutations, Accounting recognition, Ledger commitment, settlement, identity grants or the independent consumer effect. Transport evidence cannot change those states. No protected effect is executed here.

# Invariants

Bound native concurrency with policy-driven capacity, structured cancellation and scoped fences. Offline writes and replica catch-up stay provisional until authority is requalified. Recovery reconciles original operations without inventing completion or discarding prior evidence. Current scoped worker fence is required for effect admission. Fail closed for stale epoch and resolve confirmed prior results separately. This is local history or status metadata only. Nothing here sends, routes, applies a downstream effect, or proves independent business acceptance.

# Integration

~~~text
original scoped operations and qualified snapshots
   ↓
Concurrency / fencing binding
   ↓
recoverable event coordination
~~~

# Scalability

No semantic limit is imposed on eligible fencing binding work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `StaleFence`, `ResumeBlocked`, `BudgetExceeded`, `OutcomeUnknown`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `OperationId`, `Scope`, `Partition`, `Fence`, `Checkpoint`, `ResourceBudget`, `PayloadRevision`, `Outcome`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** At src/concurrency/fencing_binding.rs, use an isolated fixture for this contract: Bound native concurrency with policy-driven capacity, structured cancellation and scoped fences. Keep count and display label equal, swap the single owner ID or edition governed here, and require an explicit incompatibility without coalescing old records.

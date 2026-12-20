<!-- Resilience / local continuity; planned design only, no implementation claimed. -->

# Ownership

This file owns the local continuity contract for Events `resilience`. The planned target `src/resilience/local_continuity.rs` appears in the [pinned master](../../PLATFORM-EVENTS-DESIGN.md) at source line 2143.

# Does not own

This file does not own source business mutations, Accounting recognition, Ledger commitment, settlement, identity grants or the independent consumer effect. Transport evidence cannot change those states. No protected effect is executed here.

# Invariants

Bound native concurrency with policy-driven capacity, structured cancellation and scoped fences. Offline writes and replica catch-up stay provisional until authority is requalified. Recovery reconciles original operations without inventing completion or discarding prior evidence. Carry local continuity with the exact qualified resilience record. Do not infer another scope, source revision or owner outcome. This is local history or status metadata only. Nothing here sends, routes, applies a downstream effect, or proves independent business acceptance.

# Integration

~~~text
original scoped operations and qualified snapshots
   ↓
Resilience / local continuity
   ↓
recoverable event coordination
~~~

# Scalability

No semantic limit is imposed on eligible local continuity work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `StaleFence`, `ResumeBlocked`, `BudgetExceeded`, `OutcomeUnknown`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `OperationId`, `Scope`, `Partition`, `Fence`, `Checkpoint`, `ResourceBudget`, `PayloadRevision`, `Outcome`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** At src/resilience/local_continuity.rs, use an isolated fixture for this contract: Carry local continuity with the exact qualified resilience record. Feed a contrasting observation with identical presentation but conflicting provenance; verify the original scope and no protected effect.

<!-- Batches / batch validation; planned design only, no implementation claimed. -->

# Ownership

This file owns the batch validation contract for Events `batches`. The planned target `src/batches/batch_validation.rs` appears in the [pinned master](../../PLATFORM-EVENTS-DESIGN.md) at source line 1725.

# Does not own

This file does not own source business mutations, Accounting recognition, Ledger commitment, settlement, identity grants or the independent consumer effect. Transport evidence cannot change those states. No protected effect is executed here.

# Invariants

Bound native concurrency with policy-driven capacity, structured cancellation and scoped fences. Offline writes and replica catch-up stay provisional until authority is requalified. Recovery reconciles original operations without inventing completion or discarding prior evidence. Validate batch validation against named owner and approved requirements; integrity, scope, authenticity and completeness are separate results. This produces a local history or status view. Recording observed or derived metadata cannot publish, route, send, execute or qualify an external outcome.

# Integration

~~~text
original scoped operations and qualified snapshots
   ↓
Batches / batch validation
   ↓
recoverable event coordination
~~~

# Scalability

No semantic limit is imposed on eligible batch validation work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `StaleFence`, `ResumeBlocked`, `BudgetExceeded`, `OutcomeUnknown`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `OperationId`, `Scope`, `Partition`, `Fence`, `Checkpoint`, `ResourceBudget`, `PayloadRevision`, `Outcome`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** At src/batches/batch_validation.rs, use an isolated fixture for this contract: Validate batch validation against named owner and approved requirements; integrity, scope, authenticity and completeness are separate results. Feed a contrasting observation with identical presentation but conflicting provenance; verify the original scope and no protected effect.

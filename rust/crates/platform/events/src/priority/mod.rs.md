# Ownership

This file owns the priority module surface contract for Events `priority`. The planned target `src/priority/mod.rs` appears in the [pinned master](../../PLATFORM-EVENTS-DESIGN.md) at source line 1697.

# Does not own

This file does not own source business mutations, Accounting recognition, Ledger commitment, settlement, identity grants or the independent consumer effect. Transport evidence cannot change those states.

# Invariants

Bound native concurrency with policy-driven capacity, structured cancellation and scoped fences. Offline writes and replica catch-up stay provisional until authority is requalified. Recovery reconciles original operations without inventing completion or discarding prior evidence. Expose only declared child interfaces: `deadline_priority.rs`, `fairness_binding.rs`, `priority_definition.rs`, `priority_inversion.rs`, `priority_policy.rs`, `priority_registry.rs`, `priority_resolution.rs`, `priority_verification.rs`, `starvation_prevention.rs`. Import does not render, publish, transmit or grant access.

Priority descriptor values have their own effective editions and cannot establish observed completion ordering.

# Integration

```text
original scoped operations and qualified snapshots
   ↓
priority module surface
   ↓
recoverable event coordination
```

Preserve original scoped operation intent and qualified evidence; accepted delivery, durable source mutation, reader observation and downstream application are different.

# Scalability

No semantic limit is imposed on eligible priority module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `StaleFence`, `ResumeBlocked`, `BudgetExceeded`, `OutcomeUnknown`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `OperationId`, `Scope`, `Partition`, `Fence`, `Checkpoint`, `ResourceBudget`, `PayloadRevision`, `Outcome`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): A synthetic high priority record E1 and low priority E2 retain their declared priorities even if recorded completion time for E2 precedes E1.

Apply [F](../../EVENTS-ACCEPTANCE-156.md#f) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.

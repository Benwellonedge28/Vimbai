# Ownership

This file owns the transport failover binding contract for Events `resilience`. The planned target `src/resilience/transport_failover_binding.rs` appears in the [pinned master](../../PLATFORM-EVENTS-DESIGN.md) at source line 2144.

Exact owning design pin: [rust/crates/platform/events/PLATFORM-EVENTS-DESIGN.md:2144](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/platform/events/PLATFORM-EVENTS-DESIGN.md#L2144).

# Does not own

This file does not own source business mutations, Accounting recognition, Ledger commitment, settlement, identity grants or the independent consumer effect. Transport evidence cannot change those states.

# Invariants

Bound native concurrency with policy-driven capacity, structured cancellation and scoped fences. Offline writes and replica catch-up stay provisional until authority is requalified. Recovery reconciles original operations without inventing completion or discarding prior evidence. Carry transport failover binding with the exact qualified resilience record. Do not infer another scope, source revision or owner outcome.

**File-specific invariant:** Failover observation records old and candidate opaque transport-profile references and historical state marker, not establishing actual failover. Acceptance uses only inert synthetic records, never actual network, authority change, business effects or source migration.

# Integration

```text
original scoped operations and qualified snapshots
   ↓
transport failover binding
   ↓
recoverable event coordination
```

Preserve original scoped operation intent and qualified evidence; accepted delivery, durable source mutation, reader observation and downstream application are different.

# Scalability

No semantic limit is imposed on eligible transport failover binding work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `StaleFence`, `ResumeBlocked`, `BudgetExceeded`, `OutcomeUnknown`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `OperationId`, `Scope`, `Partition`, `Fence`, `Checkpoint`, `ResourceBudget`, `PayloadRevision`, `Outcome`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

Apply [F](../../EVENTS-ACCEPTANCE-156.md#f) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.

**File-specific proposed acceptance (NotRun):** T1 historical primary and T2 candidate replacement without confirmed switch. Preserve separate labels, no connection.

Original acceptance trace: `rust/crates/platform/events/EVENTS-ACCEPTANCE-156.md#f`. This is design qualification only; execution and owner acceptance remain NotRun.

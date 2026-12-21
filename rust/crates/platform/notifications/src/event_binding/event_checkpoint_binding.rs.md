# Ownership

This file owns the event checkpoint binding contract for Notifications `event_binding`. The planned target `src/event_binding/event_checkpoint_binding.rs` appears in the [pinned master](../../NOTIFICATIONS-DESIGN.md) at source line 1828.

# Does not own

This file does not own domain action, publication approval, financial processing or authorization grants. Only qualified sender/provider evidence can support an external delivery outcome.

# Invariants

Use bounded native concurrency with qualified worker fence and per-scope budgets. Deduplicate inputs by original source identity. Metrics report attempted, accepted and independently delivered separately; simulation is inert and does not enqueue actual delivery. For event checkpoint binding, inspect original identity and durable owner record before acting; uncertain status must not create another send or change issued history.

Retain the original event ID and scope at each checkpoint without deriving completion from it.

# Integration

```text
qualified event owners and current fenced delivery workers
   ↓
event checkpoint binding
   ↓
bounded notice generation and independent operational views
```

Preserve original scoped operation intent and qualified evidence; accepted delivery, durable source mutation, reader observation and downstream application are different.

# Scalability

No semantic limit is imposed on eligible event checkpoint binding work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `StaleFence`, `BudgetExceeded`, `OutcomeUnknown`, `DisclosureDenied`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `OperationId`, `MessageId`, `Scope`, `Fence`, `OwnerSequence`, `StageReceipt`, `MetricsBasis`, `Completeness`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Replay event A twice in scope B; one checkpoint record exists and no completed delivery is inferred.

Apply [R](../../NOTIFICATIONS-ACCEPTANCE-156.md#r) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.

# Ownership

This file owns the event binding module surface contract for Notifications `event_binding`. The planned target `src/event_binding/mod.rs` appears in the [pinned master](../../NOTIFICATIONS-DESIGN.md) at source line 1823.

# Does not own

This file does not own domain action, publication approval, financial processing or authorization grants. Only qualified sender/provider evidence can support an external delivery outcome.

# Invariants

Use bounded native concurrency with qualified worker fence and per-scope budgets. Deduplicate inputs by original source identity. Metrics report attempted, accepted and independently delivered separately; simulation is inert and does not enqueue actual delivery. Expose only declared child interfaces: `event_checkpoint_binding.rs`, `event_deduplication_binding.rs`, `event_notification_mapping.rs`, `event_provenance_binding.rs`, `event_reconciliation.rs`, `event_replay_binding.rs`, `event_schema_binding.rs`, `event_subscription_binding.rs`, `publication_binding.rs`, `realtime_delivery_binding.rs`. Import does not render, publish, transmit or grant access.

The event binding preserves source event identity and edition independently of notification generation status.

# Integration

```text
qualified event owners and current fenced delivery workers
   ↓
event binding module surface
   ↓
bounded notice generation and independent operational views
```

Preserve original scoped operation intent and qualified evidence; accepted delivery, durable source mutation, reader observation and downstream application are different.

# Scalability

No semantic limit is imposed on eligible event binding module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `StaleFence`, `BudgetExceeded`, `OutcomeUnknown`, `DisclosureDenied`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `OperationId`, `MessageId`, `Scope`, `Fence`, `OwnerSequence`, `StageReceipt`, `MetricsBasis`, `Completeness`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Event E1 is recorded but awaiting rendering; event exists while generation remains pending.

Apply [R](../../NOTIFICATIONS-ACCEPTANCE-156.md#r) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.

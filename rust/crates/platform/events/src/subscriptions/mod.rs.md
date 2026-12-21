# Ownership

This file owns the subscriptions module surface contract for Events `subscriptions`. The planned target `src/subscriptions/mod.rs` appears in the [pinned master](../../PLATFORM-EVENTS-DESIGN.md) at source line 968.

# Does not own

This file does not own source business mutations, Accounting recognition, Ledger commitment, settlement, identity grants or the independent consumer effect. Transport evidence cannot change those states.

# Invariants

Only a current fenced consumer may advance complete progress. Transport ACK, handler result and durable effect are separate evidence. Durable effects and their acknowledgement must reconcile by scoped consumer/event identity before retry. Expose only declared child interfaces: `configuration/`, `lifecycle/`, `subscription.rs`, `subscription_definition.rs`, `subscription_registry.rs`, `subscription_version.rs`, `types/`. Import does not render, publish, transmit or grant access.

A subscription view composes exact definition, lifecycle and kind metadata without conflating them with observed event processing.

# Integration

```text
qualified subscription and scoped source stream
   ↓
subscriptions module surface
   ↓
consumer processing and durable checkpoint
```

Preserve original scoped operation intent and qualified evidence; accepted delivery, durable source mutation, reader observation and downstream application are different.

# Scalability

No semantic limit is imposed on eligible subscriptions module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `StaleFence`, `HandlerUnconfirmed`, `CheckpointGap`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `ConsumerId`, `SubscriptionRevision`, `Scope`, `EventId`, `Partition`, `ExpectedCheckpoint`, `OwnerEffectReceipt`, `AckStatus`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Definition D2 for a durable kind is marked active while event E has no receipt; view remains active but E's processing state is unknown.

Apply [D](../../EVENTS-ACCEPTANCE-156.md#d) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.

# Ownership

This file owns the durable subscription contract for Events `subscriptions/types`. The planned target `src/subscriptions/types/durable_subscription.rs` appears in the [pinned master](../../../PLATFORM-EVENTS-DESIGN.md) at pinned source line 976.

# Does not own

This file does not own source business mutations, Accounting recognition, Ledger commitment, settlement, identity grants or the independent consumer effect. Transport evidence cannot change those states.

# Invariants

Only a current fenced consumer may advance complete progress. Transport ACK, handler result and durable effect are separate evidence. Durable effects and their acknowledgement must reconcile by scoped consumer/event identity before retry. Carry durable subscription with the exact qualified subscriptions / types record. Do not infer another scope, source revision or owner outcome.

Persist confirmed consumer position over replacement sessions without using transmission history as confirmation.

# Integration

```text
qualified subscription and scoped source stream
   ↓
durable subscription
   ↓
consumer processing and durable checkpoint
```

Preserve original scoped operation intent and qualified evidence; accepted delivery, durable source mutation, reader observation and downstream application are different.

# Scalability

No semantic limit is imposed on eligible durable subscription work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `StaleFence`, `HandlerUnconfirmed`, `CheckpointGap`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `ConsumerId`, `SubscriptionRevision`, `Scope`, `EventId`, `Partition`, `ExpectedCheckpoint`, `OwnerEffectReceipt`, `AckStatus`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Consumer confirms 4 and receives but fails to confirm item 5; reopen from durable state and offer 5 again with original ID.

Original acceptance context: Apply [D](../../../EVENTS-ACCEPTANCE-156.md#d) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.

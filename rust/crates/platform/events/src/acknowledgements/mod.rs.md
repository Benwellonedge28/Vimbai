# Ownership

This file owns the acknowledgements module surface contract for Events `acknowledgements`. The planned target `src/acknowledgements/mod.rs` appears in the [pinned master](../../PLATFORM-EVENTS-DESIGN.md) at source line 1151.

# Does not own

This file does not own source business mutations, Accounting recognition, Ledger commitment, settlement, identity grants or the independent consumer effect. Transport evidence cannot change those states.

# Invariants

Only a current fenced consumer may advance complete progress. Transport ACK, handler result and durable effect are separate evidence. Durable effects and their acknowledgement must reconcile by scoped consumer/event identity before retry. Expose only declared child interfaces: `acknowledgement.rs`, `acknowledgement_context.rs`, `acknowledgement_identity.rs`, `acknowledgement_policy.rs`, `acknowledgement_receipt.rs`, `acknowledgement_reconciliation.rs`, `acknowledgement_timeout.rs`, `acknowledgement_validation.rs`, `cumulative_acknowledgement.rs`, `deferred_acknowledgement.rs`, `negative_acknowledgement.rs`, `positive_acknowledgement.rs`. Import does not render, publish, transmit or grant access.

An acknowledgement summary separates receipt and qualified complete progress by original consumer and event identity.

# Integration

```text
qualified subscription and scoped source stream
   ↓
acknowledgements module surface
   ↓
consumer processing and durable checkpoint
```

Preserve original scoped operation intent and qualified evidence; accepted delivery, durable source mutation, reader observation and downstream application are different.

# Scalability

No semantic limit is imposed on eligible acknowledgements module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `StaleFence`, `HandlerUnconfirmed`, `CheckpointGap`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `ConsumerId`, `SubscriptionRevision`, `Scope`, `EventId`, `Partition`, `ExpectedCheckpoint`, `OwnerEffectReceipt`, `AckStatus`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Synthetic event E has transport receipt for consumer C but no handler result; projection shows receipt and leaves progress unqualified.

Apply [D](../../EVENTS-ACCEPTANCE-156.md#d) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.

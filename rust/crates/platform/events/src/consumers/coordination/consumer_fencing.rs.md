# Ownership

This file owns the consumer fencing contract for Events `consumers/coordination`. The planned target `src/consumers/coordination/consumer_fencing.rs` appears in the [pinned master](../../../PLATFORM-EVENTS-DESIGN.md) at source line 1207.

Exact owning design pin: [rust/crates/platform/events/PLATFORM-EVENTS-DESIGN.md:1207](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/platform/events/PLATFORM-EVENTS-DESIGN.md#L1207).

# Does not own

This file does not own source business mutations, Accounting recognition, Ledger commitment, settlement, identity grants or the independent consumer effect. Transport evidence cannot change those states.

# Invariants

Only a current fenced consumer may advance complete progress. Transport ACK, handler result and durable effect are separate evidence. Durable effects and their acknowledgement must reconcile by scoped consumer/event identity before retry. Carry consumer fencing with the exact qualified consumers / coordination record. Do not infer another scope, source revision or owner outcome.

**File-specific invariant:** Consumer coordination observation preserves opaque claim/evidence edition and recorded refusal classification, no token generation, authority transfer or control. Acceptance uses only inert synthetic records, never actual network, authority change, business effects or source migration.

# Integration

```text
qualified subscription and scoped source stream
   ↓
consumer fencing
   ↓
consumer processing and durable checkpoint
```

Preserve original scoped operation intent and qualified evidence; accepted delivery, durable source mutation, reader observation and downstream application are different.

# Scalability

No semantic limit is imposed on eligible consumer fencing work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `StaleFence`, `HandlerUnconfirmed`, `CheckpointGap`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `ConsumerId`, `SubscriptionRevision`, `Scope`, `EventId`, `Partition`, `ExpectedCheckpoint`, `OwnerEffectReceipt`, `AckStatus`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

Apply [D](../../../EVENTS-ACCEPTANCE-156.md#d) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.

**File-specific proposed acceptance (NotRun):** C1 observed claim v1 versus expected v2; report mismatch and no delivery/consumer action.

Original acceptance trace: `rust/crates/platform/events/EVENTS-ACCEPTANCE-156.md#d`. This is design qualification only; execution and owner acceptance remain NotRun.

# Ownership

This file owns the consumers module surface contract for Events `consumers`. The planned target `src/consumers/mod.rs` appears in the [pinned master](../../PLATFORM-EVENTS-DESIGN.md) at source line 1178.

Exact owning design pin: [rust/crates/platform/events/PLATFORM-EVENTS-DESIGN.md:1178](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/platform/events/PLATFORM-EVENTS-DESIGN.md#L1178).

# Does not own

This file does not own source business mutations, Accounting recognition, Ledger commitment, settlement, identity grants or the independent consumer effect. Transport evidence cannot change those states.

# Invariants

Only a current fenced consumer may advance complete progress. Transport ACK, handler result and durable effect are separate evidence. Durable effects and their acknowledgement must reconcile by scoped consumer/event identity before retry. Expose only declared child interfaces: `consumer.rs`, `consumer_context.rs`, `consumer_identity.rs`, `consumer_registry.rs`, `coordination/`, `lifecycle/`, `processing/`. Import does not render, publish, transmit or grant access.

**File-specific invariant:** The future inert facade enumerates exactly consumer.rs, consumer_context.rs, consumer_identity.rs, consumer_registry.rs, coordination/mod.rs, lifecycle/mod.rs, processing/mod.rs. Consumer catalogue and historical receipt/processing evidence descriptors preserve exact source event and consumer scope, not active consumption or data access. Enumeration never performs an operation, grants authority or migrates source. Direct owner-local child contracts: `consumer.rs.md`, `consumer_context.rs.md`, `consumer_identity.rs.md`, `consumer_registry.rs.md`, `coordination/mod.rs.md`, `lifecycle/mod.rs.md`, `processing/mod.rs.md`.

# Integration

```text
qualified subscription and scoped source stream
   ↓
consumers module surface
   ↓
consumer processing and durable checkpoint
```

Preserve original scoped operation intent and qualified evidence; accepted delivery, durable source mutation, reader observation and downstream application are different.

# Scalability

No semantic limit is imposed on eligible consumers module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `StaleFence`, `HandlerUnconfirmed`, `CheckpointGap`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `ConsumerId`, `SubscriptionRevision`, `Scope`, `EventId`, `Partition`, `ExpectedCheckpoint`, `OwnerEffectReceipt`, `AckStatus`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

Apply [D](../../EVENTS-ACCEPTANCE-156.md#d) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.

**File-specific proposed acceptance (NotRun):** E1 received label with application receipt absent, E2 unobserved; differences preserved, no subscription.

Original acceptance trace: `rust/crates/platform/events/EVENTS-ACCEPTANCE-156.md#d`. This is design qualification only; execution and owner acceptance remain NotRun.

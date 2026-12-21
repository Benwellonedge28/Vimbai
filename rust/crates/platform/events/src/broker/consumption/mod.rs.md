# Ownership

This file owns the broker / consumption module surface contract for Events `broker/consumption`. The planned target `src/broker/consumption/mod.rs` appears in the [pinned master](../../../PLATFORM-EVENTS-DESIGN.md) at source line 1359.

Exact owning design pin: [rust/crates/platform/events/PLATFORM-EVENTS-DESIGN.md:1359](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/platform/events/PLATFORM-EVENTS-DESIGN.md#L1359).

# Does not own

This file does not own source business mutations, Accounting recognition, Ledger commitment, settlement, identity grants or the independent consumer effect. Transport evidence cannot change those states.

# Invariants

Delivery is per qualified route and audience. Distinguish deferred, accepted by transport, handler-applied, rejected and outcome unknown. No implicit destination or recipient expansion on retry; current policy applies before external effect. Expose only declared child interfaces: `acknowledgement_binding.rs`, `broker_consumer.rs`, `consumer_recovery.rs`, `consumption_health.rs`, `prefetch_binding.rs`. Import does not render, publish, transmit or grant access.

**File-specific invariant:** The future inert facade enumerates exactly acknowledgement_binding.rs, broker_consumer.rs, consumer_recovery.rs, consumption_health.rs, prefetch_binding.rs. Consumer profile and historical receipt/recovery observation descriptors do not process data or establish owner effect. Enumeration never performs an operation, grants authority or migrates source. Direct owner-local child contracts: `acknowledgement_binding.rs.md`, `broker_consumer.rs.md`, `consumer_recovery.rs.md`, `consumption_health.rs.md`, `prefetch_binding.rs.md`.

# Integration

```text
authorized dispatch intent and configured provider bindings
   ↓
broker / consumption module surface
   ↓
transport attempt and independent consumer receipt review
```

Preserve original scoped operation intent and qualified evidence; accepted delivery, durable source mutation, reader observation and downstream application are different.

# Scalability

No semantic limit is imposed on eligible broker / consumption module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `RouteUnqualified`, `TransportUnavailable`, `ReceiptMissing`, `OutcomeUnknown`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `DeliveryId`, `OriginalEventId`, `AttemptId`, `RouteEdition`, `ProviderRef`, `TransportReceipt`, `ConsumerReceipt`, `Outcome`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

Apply [C](../../../EVENTS-ACCEPTANCE-156.md#c) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.

**File-specific proposed acceptance (NotRun):** C1 receipt label with consumer processing unknown, C2 no receipt. Preserve states, no consumption.

Original acceptance trace: `rust/crates/platform/events/EVENTS-ACCEPTANCE-156.md#c`. This is design qualification only; execution and owner acceptance remain NotRun.

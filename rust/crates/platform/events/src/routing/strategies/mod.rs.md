# Ownership

This file owns the routing / strategies module surface contract for Events `routing/strategies`. The planned target `src/routing/strategies/mod.rs` appears in the [pinned master](../../../PLATFORM-EVENTS-DESIGN.md) at source line 1059.

Exact owning design pin: [rust/crates/platform/events/PLATFORM-EVENTS-DESIGN.md:1059](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/platform/events/PLATFORM-EVENTS-DESIGN.md#L1059).

# Does not own

This file does not own source business mutations, Accounting recognition, Ledger commitment, settlement, identity grants or the independent consumer effect. Transport evidence cannot change those states.

# Invariants

Delivery is per qualified route and audience. Distinguish deferred, accepted by transport, handler-applied, rejected and outcome unknown. No implicit destination or recipient expansion on retry; current policy applies before external effect. Expose only declared child interfaces: `content_routing.rs`, `direct_routing.rs`, `fanout_routing.rs`, `federated_routing.rs`, `partition_routing.rs`, `topic_routing.rs`. Import does not render, publish, transmit or grant access.

**File-specific invariant:** The future inert facade exposes exactly these declared child interface descriptors: content_routing.rs, direct_routing.rs, fanout_routing.rs, federated_routing.rs, partition_routing.rs, topic_routing.rs. Strategy catalogue enumerates declared categories without resolving destinations or transmitting anything. No import or enumeration performs an operation, grants rights or migrates active source. Direct owner-local child contracts: `content_routing.rs.md`, `direct_routing.rs.md`, `fanout_routing.rs.md`, `federated_routing.rs.md`, `partition_routing.rs.md`, `topic_routing.rs.md`.

# Integration

```text
authorized dispatch intent and configured provider bindings
   ↓
routing / strategies module surface
   ↓
transport attempt and independent consumer receipt review
```

Preserve original scoped operation intent and qualified evidence; accepted delivery, durable source mutation, reader observation and downstream application are different.

# Scalability

No semantic limit is imposed on eligible routing / strategies module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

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

**File-specific proposed acceptance (NotRun):** Content profile and topic profile same title remain distinct category metadata, no routes selected or payload consulted.

Original acceptance trace: `rust/crates/platform/events/EVENTS-ACCEPTANCE-156.md#c`. This is design qualification only; execution and owner acceptance remain NotRun.

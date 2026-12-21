# Ownership

This file owns the delivery module surface contract for Events `delivery`. The planned target `src/delivery/mod.rs` appears in the [pinned master](../../PLATFORM-EVENTS-DESIGN.md) at source line 1092.

Exact owning design pin: [rust/crates/platform/events/PLATFORM-EVENTS-DESIGN.md:1092](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/platform/events/PLATFORM-EVENTS-DESIGN.md#L1092).

# Does not own

This file does not own source business mutations, Accounting recognition, Ledger commitment, settlement, identity grants or the independent consumer effect. Transport evidence cannot change those states.

# Invariants

Delivery is per qualified route and audience. Distinguish deferred, accepted by transport, handler-applied, rejected and outcome unknown. No implicit destination or recipient expansion on retry; current policy applies before external effect. Expose only declared child interfaces: `attempts/`, `delivery_context.rs`, `delivery_identity.rs`, `delivery_policy.rs`, `delivery_request.rs`, `modes/`, `outcomes/`, `scheduling/`. Import does not render, publish, transmit or grant access.

**File-specific invariant:** The future inert facade enumerates exactly attempts/mod.rs, delivery_context.rs, delivery_identity.rs, delivery_policy.rs, delivery_request.rs, modes/mod.rs, outcomes/mod.rs, scheduling/mod.rs. Delivery contract catalogue keeps declared modes, scheduling descriptors and historical observed stage/evidence separate. Enumeration never performs an operation, grants authority or migrates source. Direct owner-local child contracts: `attempts/mod.rs.md`, `delivery_context.rs.md`, `delivery_identity.rs.md`, `delivery_policy.rs.md`, `delivery_request.rs.md`, `modes/mod.rs.md`, `outcomes/mod.rs.md`, `scheduling/mod.rs.md`.

# Integration

```text
authorized dispatch intent and configured provider bindings
   ↓
delivery module surface
   ↓
transport attempt and independent consumer receipt review
```

Preserve original scoped operation intent and qualified evidence; accepted delivery, durable source mutation, reader observation and downstream application are different.

# Scalability

No semantic limit is imposed on eligible delivery module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `RouteUnqualified`, `TransportUnavailable`, `ReceiptMissing`, `OutcomeUnknown`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `DeliveryId`, `OriginalEventId`, `AttemptId`, `RouteEdition`, `ProviderRef`, `TransportReceipt`, `ConsumerReceipt`, `Outcome`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

Apply [C](../../EVENTS-ACCEPTANCE-156.md#c) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.

**File-specific proposed acceptance (NotRun):** D1 acknowledged without applied receipt; D2 dispatched without ack. Preserve distinct states, no delivery or source effect.

Original acceptance trace: `rust/crates/platform/events/EVENTS-ACCEPTANCE-156.md#c`. This is design qualification only; execution and owner acceptance remain NotRun.

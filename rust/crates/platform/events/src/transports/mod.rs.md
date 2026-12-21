# Ownership

This file owns the transports module surface contract for Events `transports`. The planned target `src/transports/mod.rs` appears in the [pinned master](../../PLATFORM-EVENTS-DESIGN.md) at source line 1379.

Exact owning design pin: [rust/crates/platform/events/PLATFORM-EVENTS-DESIGN.md:1379](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/platform/events/PLATFORM-EVENTS-DESIGN.md#L1379).

# Does not own

This file does not own source business mutations, Accounting recognition, Ledger commitment, settlement, identity grants or the independent consumer effect. Transport evidence cannot change those states.

# Invariants

Delivery is per qualified route and audience. Distinguish deferred, accepted by transport, handler-applied, rejected and outcome unknown. No implicit destination or recipient expansion on retry; current policy applies before external effect. Expose only declared child interfaces: `amqp/`, `external/`, `local/`, `streaming/`, `transport.rs`, `transport_capabilities.rs`, `transport_contract.rs`, `transport_registry.rs`. Import does not render, publish, transmit or grant access.

**File-specific invariant:** The future inert facade enumerates exactly amqp/mod.rs, external/mod.rs, local/mod.rs, streaming/mod.rs, transport.rs, transport_capabilities.rs, transport_contract.rs, transport_registry.rs. Declared protocol/interface schemas and observed result categories are catalogue metadata, not endpoints or operations. Enumeration never performs an operation, grants authority or migrates source. Direct owner-local child contracts: `amqp/mod.rs.md`, `external/mod.rs.md`, `local/mod.rs.md`, `streaming/mod.rs.md`, `transport.rs.md`, `transport_capabilities.rs.md`, `transport_contract.rs.md`, `transport_registry.rs.md`.

# Integration

```text
authorized dispatch intent and configured provider bindings
   ↓
transports module surface
   ↓
transport attempt and independent consumer receipt review
```

Preserve original scoped operation intent and qualified evidence; accepted delivery, durable source mutation, reader observation and downstream application are different.

# Scalability

No semantic limit is imposed on eligible transports module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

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

**File-specific proposed acceptance (NotRun):** Toy transport catalogue T1 declares revision v1 while provider observation reports v2. Preserve both revisions, mark readiness unresolved, and do not infer connection or delivery. NotRun.

Original acceptance trace: `rust/crates/platform/events/EVENTS-ACCEPTANCE-156.md#c`. This is design qualification only; execution and owner acceptance remain NotRun.

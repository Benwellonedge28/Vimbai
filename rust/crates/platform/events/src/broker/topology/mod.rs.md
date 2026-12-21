# Ownership

This file owns the broker / topology module surface contract for Events `broker/topology`. The planned target `src/broker/topology/mod.rs` appears in the [pinned master](../../../PLATFORM-EVENTS-DESIGN.md) at source line 1367.

Exact repository placement verified against [pinned master](../../../PLATFORM-EVENTS-DESIGN.md) line 1367 for `rust/crates/platform/events/src/broker/topology/mod.rs`. Planned design only, not implementation evidence.

# Does not own

This file does not own source business mutations, Accounting recognition, Ledger commitment, settlement, identity grants or the independent consumer effect. Transport evidence cannot change those states.

# Invariants

Delivery is per qualified route and audience. Distinguish deferred, accepted by transport, handler-applied, rejected and outcome unknown. No implicit destination or recipient expansion on retry; current policy applies before external effect. Expose only declared child interfaces: `binding_definition.rs`, `exchange_definition.rs`, `queue_definition.rs`, `topology_reconciliation.rs`, `topology_validation.rs`. Import does not render, publish, transmit or grant access.

Reconciliation rule: The future inert facade exposes exactly these declared child interface descriptors: binding_definition.rs, exchange_definition.rs, queue_definition.rs, topology_reconciliation.rs, topology_validation.rs. Topology metadata describes declared entities and relationships without provisioning a broker. No import or enumeration performs an operation, grants rights or migrates active source.

Exact direct planned child contracts: `binding_definition.rs.md`, `exchange_definition.rs.md`, `queue_definition.rs.md`, `topology_reconciliation.rs.md`, `topology_validation.rs.md`.

# Integration

```text
authorized dispatch intent and configured provider bindings
   ↓
broker / topology module surface
   ↓
transport attempt and independent consumer receipt review
```

Preserve original scoped operation intent and qualified evidence; accepted delivery, durable source mutation, reader observation and downstream application are different.

# Scalability

No semantic limit is imposed on eligible broker / topology module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `RouteUnqualified`, `TransportUnavailable`, `ReceiptMissing`, `OutcomeUnknown`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `DeliveryId`, `OriginalEventId`, `AttemptId`, `RouteEdition`, `ProviderRef`, `TransportReceipt`, `ConsumerReceipt`, `Outcome`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): A declared exchange has no queue reference while another includes Q1; keep topology descriptions distinct with zero live resources created.

Case trace: [c](../../../EVENTS-ACCEPTANCE-156.md#c).

Apply [C](../../../EVENTS-ACCEPTANCE-156.md#c) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.

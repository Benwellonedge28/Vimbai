# Ownership

This file owns the exchange definition contract for Events `broker/topology`. The planned target `src/broker/topology/exchange_definition.rs` appears in the [pinned master](../../../PLATFORM-EVENTS-DESIGN.md) at source line 1368.

Exact repository placement verified against [pinned master](../../../PLATFORM-EVENTS-DESIGN.md) line 1368 for `rust/crates/platform/events/src/broker/topology/exchange_definition.rs`. Planned design only, not implementation evidence.

# Does not own

This file does not own source business mutations, Accounting recognition, Ledger commitment, settlement, identity grants or the independent consumer effect. Transport evidence cannot change those states.

# Invariants

Delivery is per qualified route and audience. Distinguish deferred, accepted by transport, handler-applied, rejected and outcome unknown. No implicit destination or recipient expansion on retry; current policy applies before external effect. Carry exchange definition with the exact qualified broker / topology record. Do not infer another scope, source revision or owner outcome.

Reconciliation rule: Broker topology catalogue stores declared exchange identity and edition independently of actual provisioned infrastructure. Only an inert planned record is specified; it does not initiate any operation or migrate active source.

# Integration

```text
authorized dispatch intent and configured provider bindings
   ↓
exchange definition
   ↓
transport attempt and independent consumer receipt review
```

Preserve original scoped operation intent and qualified evidence; accepted delivery, durable source mutation, reader observation and downstream application are different.

# Scalability

No semantic limit is imposed on eligible exchange definition work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `RouteUnqualified`, `TransportUnavailable`, `ReceiptMissing`, `OutcomeUnknown`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `DeliveryId`, `OriginalEventId`, `AttemptId`, `RouteEdition`, `ProviderRef`, `TransportReceipt`, `ConsumerReceipt`, `Outcome`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Exchange descriptor X1 edition 1 and X1 edition 2 have distinct declaration revisions; no runtime topology exists in fixture.

Case trace: [c](../../../EVENTS-ACCEPTANCE-156.md#c).

Apply [C](../../../EVENTS-ACCEPTANCE-156.md#c) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.

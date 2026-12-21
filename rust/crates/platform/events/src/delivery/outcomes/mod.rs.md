# Ownership

This file owns the delivery / outcomes module surface contract for Events `delivery/outcomes`. The planned target `src/delivery/outcomes/mod.rs` appears in the [pinned master](../../../PLATFORM-EVENTS-DESIGN.md) at source line 1121.

Exact repository placement verified against [pinned master](../../../PLATFORM-EVENTS-DESIGN.md) line 1121 for `rust/crates/platform/events/src/delivery/outcomes/mod.rs`. Planned design only, not implementation evidence.

# Does not own

This file does not own source business mutations, Accounting recognition, Ledger commitment, settlement, identity grants or the independent consumer effect. Transport evidence cannot change those states.

# Invariants

Delivery is per qualified route and audience. Distinguish deferred, accepted by transport, handler-applied, rejected and outcome unknown. No implicit destination or recipient expansion on retry; current policy applies before external effect. Expose only declared child interfaces: `acknowledged.rs`, `dispatched.rs`, `failed.rs`, `indeterminate.rs`, `pending.rs`, `processed.rs`, `received.rs`, `transport_accepted.rs`. Import does not render, publish, transmit or grant access.

Reconciliation rule: The future inert facade exposes exactly these declared child interface descriptors: acknowledged.rs, dispatched.rs, failed.rs, indeterminate.rs, pending.rs, processed.rs, received.rs, transport_accepted.rs. Observed stage categories and independent owner outcomes are separate. No import or enumeration performs an operation, grants rights or migrates active source.

Exact direct planned child contracts: `acknowledged.rs.md`, `dispatched.rs.md`, `failed.rs.md`, `indeterminate.rs.md`, `pending.rs.md`, `processed.rs.md`, `received.rs.md`, `transport_accepted.rs.md`.

# Integration

```text
authorized dispatch intent and configured provider bindings
   ↓
delivery / outcomes module surface
   ↓
transport attempt and independent consumer receipt review
```

Preserve original scoped operation intent and qualified evidence; accepted delivery, durable source mutation, reader observation and downstream application are different.

# Scalability

No semantic limit is imposed on eligible delivery / outcomes module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `RouteUnqualified`, `TransportUnavailable`, `ReceiptMissing`, `OutcomeUnknown`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `DeliveryId`, `OriginalEventId`, `AttemptId`, `RouteEdition`, `ProviderRef`, `TransportReceipt`, `ConsumerReceipt`, `Outcome`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): A dispatched observation and an acknowledged observation have distinct categories; facade metadata leaves consumer application unknown.

Case trace: [c](../../../EVENTS-ACCEPTANCE-156.md#c).

Apply [C](../../../EVENTS-ACCEPTANCE-156.md#c) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.

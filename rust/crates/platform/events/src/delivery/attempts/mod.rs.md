# Ownership

This file owns the delivery / attempts module surface contract for Events `delivery/attempts`. The planned target `src/delivery/attempts/mod.rs` appears in the [pinned master](../../../PLATFORM-EVENTS-DESIGN.md) at source line 1106.

Exact planned location: [pinned master](../../../PLATFORM-EVENTS-DESIGN.md) line 1106; design only, not implementation or execution evidence.

# Does not own

This file does not own source business mutations, Accounting recognition, Ledger commitment, settlement, identity grants or the independent consumer effect. Transport evidence cannot change those states.

# Invariants

Delivery is per qualified route and audience. Distinguish deferred, accepted by transport, handler-applied, rejected and outcome unknown. No implicit destination or recipient expansion on retry; current policy applies before external effect. Expose only declared child interfaces: `attempt_history.rs`, `attempt_identity.rs`, `attempt_receipt.rs`, `attempt_result.rs`, `delivery_attempt.rs`. Import does not render, publish, transmit or grant access.

Reconciliation rule: Attempt facade records original event and attempt IDs independently of confirmed consumer result. Exact direct child contracts: `attempt_history.rs`, `attempt_identity.rs`, `attempt_receipt.rs`, `attempt_result.rs`, `delivery_attempt.rs`.

# Integration

```text
authorized dispatch intent and configured provider bindings
   ↓
delivery / attempts module surface
   ↓
transport attempt and independent consumer receipt review
```

Preserve original scoped operation intent and qualified evidence; accepted delivery, durable source mutation, reader observation and downstream application are different.

# Scalability

No semantic limit is imposed on eligible delivery / attempts module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `RouteUnqualified`, `TransportUnavailable`, `ReceiptMissing`, `OutcomeUnknown`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `DeliveryId`, `OriginalEventId`, `AttemptId`, `RouteEdition`, `ProviderRef`, `TransportReceipt`, `ConsumerReceipt`, `Outcome`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Two attempts A1 A2 on E1 have one acknowledgement and no consumer result; retain both attempts and unknown result.

Apply [C](../../../EVENTS-ACCEPTANCE-156.md#c) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.

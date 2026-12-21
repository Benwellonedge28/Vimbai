# Ownership

This file owns the reconnection policy contract for Events `broker/connections`. The planned target `src/broker/connections/reconnection_policy.rs` appears in the [pinned master](../../../PLATFORM-EVENTS-DESIGN.md) at source line 1348.

Exact owning design pin: [rust/crates/platform/events/PLATFORM-EVENTS-DESIGN.md:1348](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/platform/events/PLATFORM-EVENTS-DESIGN.md#L1348).

# Does not own

This file does not own source business mutations, Accounting recognition, Ledger commitment, settlement, identity grants or the independent consumer effect. Transport evidence cannot change those states.

# Invariants

Delivery is per qualified route and audience. Distinguish deferred, accepted by transport, handler-applied, rejected and outcome unknown. No implicit destination or recipient expansion on retry; current policy applies before external effect. Carry reconnection policy with the exact qualified broker / connections record. Do not infer another scope, source revision or owner outcome.

**File-specific invariant:** Reconnection policy metadata stores declared profile and edition separately from a historical state observation, never requests reconnect. Acceptance uses only inert synthetic records, never actual network, authority change, business effects or source migration.

# Integration

```text
authorized dispatch intent and configured provider bindings
   ↓
reconnection policy
   ↓
transport attempt and independent consumer receipt review
```

Preserve original scoped operation intent and qualified evidence; accepted delivery, durable source mutation, reader observation and downstream application are different.

# Scalability

No semantic limit is imposed on eligible reconnection policy work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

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

**File-specific proposed acceptance (NotRun):** R1/v1 declared reconnect category, R1/v2 unknown observation; keep labels and no connection.

Original acceptance trace: `rust/crates/platform/events/EVENTS-ACCEPTANCE-156.md#c`. This is design qualification only; execution and owner acceptance remain NotRun.

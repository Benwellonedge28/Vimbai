# Ownership

This file owns the broker publication contract for Events `broker/publication`. The planned target `src/broker/publication/broker_publication.rs` appears in the [pinned master](../../../PLATFORM-EVENTS-DESIGN.md) at source line 1353.

Exact owning design pin: [rust/crates/platform/events/PLATFORM-EVENTS-DESIGN.md:1353](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/platform/events/PLATFORM-EVENTS-DESIGN.md#L1353).

# Does not own

This file does not own source business mutations, Accounting recognition, Ledger commitment, settlement, identity grants or the independent consumer effect. Transport evidence cannot change those states.

# Invariants

Delivery is per qualified route and audience. Distinguish deferred, accepted by transport, handler-applied, rejected and outcome unknown. No implicit destination or recipient expansion on retry; current policy applies before external effect. Qualify broker publication against current authority for the exact audience and artifact edition. A stale grant or review cannot authorize a new effect.

**File-specific invariant:** Publication metadata identifies original event and publication observation, separate from transport and consumer application. This is inert proposed record metadata, not an actual operation or source migration.

# Integration

```text
authorized dispatch intent and configured provider bindings
   ↓
broker publication
   ↓
transport attempt and independent consumer receipt review
```

Preserve original scoped operation intent and qualified evidence; accepted delivery, durable source mutation, reader observation and downstream application are different.

# Scalability

No semantic limit is imposed on eligible broker publication work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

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

**File-specific proposed acceptance (NotRun):** P1 recorded broker publication and no receipt, P2 absent observation. Distinct labels, no send.

Original acceptance trace: `rust/crates/platform/events/EVENTS-ACCEPTANCE-156.md#c`. This is design qualification only; execution and owner acceptance remain NotRun.

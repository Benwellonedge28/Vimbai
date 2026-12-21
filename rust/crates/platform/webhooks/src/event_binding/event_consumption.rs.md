# Ownership

This file owns the event consumption contract for Webhooks `event_binding`. The planned target `src/event_binding/event_consumption.rs` appears in the [pinned master](../../WEBHOOKS-DESIGN.md) at source line 616.

Exact owning design pin: [rust/crates/platform/webhooks/WEBHOOKS-DESIGN.md:616](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/platform/webhooks/WEBHOOKS-DESIGN.md#L616).

# Does not own

This file does not own event occurrence, business processing, permissions, cryptographic primitives, payment or ledger posting.

# Invariants

Keep immutable source ID, scope and version. Use approved integrity and authentication library interfaces only, with restricted payload projection; validation does not make receiver processing true. For event consumption, record the event binding fact with effective scope and source edition. A request or transport result cannot advance independent business state.

**File-specific invariant:** Event consumption observation binds exact original event ID and recorded source revision. A checkpoint reference from another revision cannot qualify this event as processed.

# Integration

```text
qualified source event and permitted recipient projection
   ↓
event consumption
   ↓
approved transport boundary
```

Preserve original scoped source and exact evidence; staged, admitted, transport acknowledged, receiver processed, and independently applied are distinct.

# Scalability

No semantic limit is imposed on eligible event consumption work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `EnvelopeInvalid`, `SchemaUnsupported`, `ProjectionDenied`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `event_id`, `envelope_version`, `recipient_scope`, `payload_edition`, `evidence_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

Apply [W02](../../WEBHOOKS-ACCEPTANCE-169.md#w02) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.

**File-specific proposed acceptance (NotRun):** Fixture E2 has a consumption report naming E1. E2 remains unobserved/unknown and no duplicate consumption or new transfer occurs.

Original acceptance trace: `rust/crates/platform/webhooks/WEBHOOKS-ACCEPTANCE-169.md#w02`. This is design qualification only; execution and owner acceptance remain NotRun.

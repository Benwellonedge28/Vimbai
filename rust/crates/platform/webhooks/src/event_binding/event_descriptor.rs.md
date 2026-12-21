# Ownership

This file owns the event descriptor contract for Webhooks `event_binding`. The planned target `src/event_binding/event_descriptor.rs` appears in the [pinned master](../../WEBHOOKS-DESIGN.md) at source line 608.

Exact planned placement: [pinned master](../../WEBHOOKS-DESIGN.md) at source line 608; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own event occurrence, business processing, permissions, cryptographic primitives, payment or ledger posting.

# Invariants

Keep immutable source ID, scope and version. Use approved integrity and authentication library interfaces only, with restricted payload projection; validation does not make receiver processing true. For event descriptor, record the event binding fact with effective scope and source edition. A request or transport result cannot advance independent business state.

Reconciliation rule: An event descriptor records declared category, original event identity and source edition independent of downstream observations.

# Integration

```text
qualified source event and permitted recipient projection
   ↓
event descriptor
   ↓
approved transport boundary
```

Preserve original scoped source and exact evidence; staged, admitted, transport acknowledged, receiver processed, and independently applied are distinct.

# Scalability

No semantic limit is imposed on eligible event descriptor work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `EnvelopeInvalid`, `SchemaUnsupported`, `ProjectionDenied`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `event_id`, `envelope_version`, `recipient_scope`, `payload_edition`, `evidence_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Read fictional reminder event EV1 schema 2 with no delivery outcome; return descriptor and outcome unknown.

Apply [W02](../../WEBHOOKS-ACCEPTANCE-169.md#w02) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.

# Ownership

This file owns the attempt descriptor contract for Webhooks `delivery/attempts`. The planned target `src/delivery/attempts/attempt_descriptor.rs` appears in the [pinned master](../../../WEBHOOKS-DESIGN.md) at source line 1108.

Exact planned placement: [pinned master](../../../WEBHOOKS-DESIGN.md) at source line 1108; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own event occurrence, business processing, permissions, cryptographic primitives, payment or ledger posting.

# Invariants

Transport response, receiver processing and business effects are separate facts. Only matching receiver-side evidence can confirm its handling. For attempt descriptor, record the delivery / attempts fact with effective scope and source edition. A request or transport result cannot advance independent business state.

Reconciliation rule: An attempt descriptor retains original delivery identity and declared attempt number, not observed completion.

# Integration

```text
durable event and scoped delivery intent
   ↓
attempt descriptor
   ↓
delivery outcome reconciliation
```

Preserve original scoped source and exact evidence; staged, admitted, transport acknowledged, receiver processed, and independently applied are distinct.

# Scalability

No semantic limit is imposed on eligible attempt descriptor work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `TransportUnknown`, `ReceiverUnconfirmed`, `SequenceBlocked`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `delivery_id`, `attempt_id`, `recipient_scope`, `transport_status`, `receiver_evidence_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Read synthetic attempt A2 linked to D1 with no outcome observation; show A2 and unknown outcome.

Apply [W03](../../../WEBHOOKS-ACCEPTANCE-169.md#w03) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.

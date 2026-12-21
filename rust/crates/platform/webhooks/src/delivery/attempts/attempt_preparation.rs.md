# Ownership

This file owns the attempt preparation contract for Webhooks `delivery/attempts`. The planned target `src/delivery/attempts/attempt_preparation.rs` appears in the [pinned master](../../../WEBHOOKS-DESIGN.md) at source line 1109.

Exact planned placement: [pinned master](../../../WEBHOOKS-DESIGN.md) at source line 1109; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own event occurrence, business processing, permissions, cryptographic primitives, payment or ledger posting.

# Invariants

Transport response, receiver processing and business effects are separate facts. Only matching receiver-side evidence can confirm its handling. For attempt preparation, record the delivery / attempts fact with effective scope and source edition. A request or transport result cannot advance independent business state.

Reconciliation rule: A prepared attempt record describes local proposed work and remains distinct from an observed send or receipt.

# Integration

```text
durable event and scoped delivery intent
   ↓
attempt preparation
   ↓
delivery outcome reconciliation
```

Preserve original scoped source and exact evidence; staged, admitted, transport acknowledged, receiver processed, and independently applied are distinct.

# Scalability

No semantic limit is imposed on eligible attempt preparation work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `TransportUnknown`, `ReceiverUnconfirmed`, `SequenceBlocked`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `delivery_id`, `attempt_id`, `recipient_scope`, `transport_status`, `receiver_evidence_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Read fictional planned attempt A1 prepared and no corresponding delivery observation; return proposed record only.

Apply [W03](../../../WEBHOOKS-ACCEPTANCE-169.md#w03) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.

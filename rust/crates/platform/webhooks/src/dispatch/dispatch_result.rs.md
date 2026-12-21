# Ownership

This file owns the dispatch result contract for Webhooks `dispatch`. The planned target `src/dispatch/dispatch_result.rs` appears in the [pinned master](../../WEBHOOKS-DESIGN.md) at source line 1023.

Exact planned location: [pinned master](../../WEBHOOKS-DESIGN.md) line 1023; design only, not implementation or execution evidence.

# Does not own

This file does not own event occurrence, business processing, permissions, cryptographic primitives, payment or ledger posting.

# Invariants

Transport response, receiver processing and business effects are separate facts. Only matching receiver-side evidence can confirm its handling. For dispatch result, record transport, receiver processing and owner effect separately, using the same scoped original operation. No independent effect can be inferred from status labels.

Reconciliation rule: Dispatch result record separates attempt observed, delivery confirmed and downstream processing observed, without initiating dispatch.

# Integration

```text
durable event and scoped delivery intent
   ↓
dispatch result
   ↓
delivery outcome reconciliation
```

Preserve original scoped source and exact evidence; staged, admitted, transport acknowledged, receiver processed, and independently applied are distinct.

# Scalability

No semantic limit is imposed on eligible dispatch result work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `TransportUnknown`, `ReceiverUnconfirmed`, `SequenceBlocked`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `delivery_id`, `attempt_id`, `recipient_scope`, `transport_status`, `receiver_evidence_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): A synthetic attempt observation with no receipt and no processing evidence remains unconfirmed on those two axes.

Apply [W03](../../WEBHOOKS-ACCEPTANCE-169.md#w03) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.

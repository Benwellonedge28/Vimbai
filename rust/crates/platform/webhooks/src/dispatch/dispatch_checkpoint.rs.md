# Ownership

This file owns the dispatch checkpoint contract for Webhooks `dispatch`. The planned target `src/dispatch/dispatch_checkpoint.rs` appears in the [pinned master](../../WEBHOOKS-DESIGN.md) at source line 1024.

Exact planned location: [pinned master](../../WEBHOOKS-DESIGN.md) line 1024; design only, not implementation or execution evidence.

# Does not own

This file does not own event occurrence, business processing, permissions, cryptographic primitives, payment or ledger posting.

# Invariants

Transport response, receiver processing and business effects are separate facts. Only matching receiver-side evidence can confirm its handling. For dispatch checkpoint, resolve the original scoped identity and durable checkpoint. Preserve unresolved outcomes; never infer failure or success after a lost reply.

Reconciliation rule: Dispatch checkpoint retains exact observed item identity and the completeness status of its record set.

# Integration

```text
durable event and scoped delivery intent
   ↓
dispatch checkpoint
   ↓
delivery outcome reconciliation
```

Preserve original scoped source and exact evidence; staged, admitted, transport acknowledged, receiver processed, and independently applied are distinct.

# Scalability

No semantic limit is imposed on eligible dispatch checkpoint work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `TransportUnknown`, `ReceiverUnconfirmed`, `SequenceBlocked`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `delivery_id`, `attempt_id`, `recipient_scope`, `transport_status`, `receiver_evidence_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Checkpoint references item A while B remains unknown; completeness remains partial and B is not treated as confirmed.

Apply [W03](../../WEBHOOKS-ACCEPTANCE-169.md#w03) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.

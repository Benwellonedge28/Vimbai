# Ownership

This file owns the delivery / attempts module surface contract for Webhooks `delivery/attempts`. The planned target `src/delivery/attempts/mod.rs` appears in the [pinned master](../../../WEBHOOKS-DESIGN.md) at source line 1106.

Exact planned location: [pinned master](../../../WEBHOOKS-DESIGN.md) line 1106; design only, not implementation or execution evidence.

# Does not own

This file does not own event occurrence, business processing, permissions, cryptographic primitives, payment or ledger posting.

# Invariants

Transport response, receiver processing and business effects are separate facts. Only matching receiver-side evidence can confirm its handling. Expose the mapped local interfaces: `attempt_descriptor.rs`, `attempt_history.rs`, `attempt_preparation.rs`, `attempt_result.rs`, `attempt_validation.rs`, `delivery_attempt.rs`. Importing does not call a provider, dispatch delivery or apply effects.

Reconciliation rule: Attempt observations remain individually addressable and never substitute repeated acknowledgement for independent consumer evidence. Exact direct child contracts: `attempt_descriptor.rs`, `attempt_history.rs`, `attempt_preparation.rs`, `attempt_result.rs`, `attempt_validation.rs`, `delivery_attempt.rs`.

# Integration

```text
durable event and scoped delivery intent
   ↓
delivery / attempts module surface
   ↓
delivery outcome reconciliation
```

Preserve original scoped source and exact evidence; staged, admitted, transport acknowledged, receiver processed, and independently applied are distinct.

# Scalability

No semantic limit is imposed on eligible delivery / attempts module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `TransportUnknown`, `ReceiverUnconfirmed`, `SequenceBlocked`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `delivery_id`, `attempt_id`, `recipient_scope`, `transport_status`, `receiver_evidence_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Attempts A1/A2 have acknowledgements; no consumer result; keep two attempts and neither completed.

Apply [W03](../../../WEBHOOKS-ACCEPTANCE-169.md#w03) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.

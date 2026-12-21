# Ownership

This file owns the acknowledge contract for Webhooks `delivery/transitions`. The planned target `src/delivery/transitions/acknowledge.rs` appears in the [pinned master](../../../WEBHOOKS-DESIGN.md) at source line 1127.

Exact owning design pin: [rust/crates/platform/webhooks/WEBHOOKS-DESIGN.md:1127](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/platform/webhooks/WEBHOOKS-DESIGN.md#L1127).

# Does not own

This file does not own event occurrence, business processing, permissions, cryptographic primitives, payment or ledger posting.

# Invariants

Transport response, receiver processing and business effects are separate facts. Only matching receiver-side evidence can confirm its handling. For acknowledge, record transport, receiver processing and owner effect separately, using the same scoped original operation. No independent effect can be inferred from status labels.

**File-specific invariant:** Acknowledgement observation links exact original delivery and independently reported evidence grade. Repeated same evidence preserves one acknowledgement; mismatched delivery remains unresolved.

# Integration

```text
durable event and scoped delivery intent
   ↓
acknowledge
   ↓
delivery outcome reconciliation
```

Preserve original scoped source and exact evidence; staged, admitted, transport acknowledged, receiver processed, and independently applied are distinct.

# Scalability

No semantic limit is imposed on eligible acknowledge work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `TransportUnknown`, `ReceiverUnconfirmed`, `SequenceBlocked`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `delivery_id`, `attempt_id`, `recipient_scope`, `transport_status`, `receiver_evidence_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

Apply [W03](../../../WEBHOOKS-ACCEPTANCE-169.md#w03) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.

**File-specific proposed acceptance (NotRun):** Toy report references D1 while acknowledgement request references D2; D2 remains unacknowledged, D1 previously observed status unchanged.

Original acceptance trace: `rust/crates/platform/webhooks/WEBHOOKS-ACCEPTANCE-169.md#w03`. This is design qualification only; execution and owner acceptance remain NotRun.

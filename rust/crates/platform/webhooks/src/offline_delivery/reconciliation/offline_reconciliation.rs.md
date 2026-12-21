# Ownership

This file owns the offline reconciliation contract for Webhooks `offline_delivery/reconciliation`. The planned target `src/offline_delivery/reconciliation/offline_reconciliation.rs` appears in the [pinned master](../../../WEBHOOKS-DESIGN.md) at source line 1508.

Exact repository placement verified against pinned master line 1508; planned design only, not implementation evidence.

# Does not own

This file does not own event occurrence, business processing, permissions, cryptographic primitives, payment or ledger posting.

# Invariants

Retry the original scoped identity under configured policy; timeout requires evidence lookup where supported and cannot prove sender failure. Manual replay checks current recipient authority. For offline reconciliation, resolve the original scoped identity and durable checkpoint. Preserve unresolved outcomes; never infer failure or success after a lost reply.

Reconciliation rule: Reconciliation report distinguishes observed local queue record from authoritative receipt.

# Integration

```text
original intent, previous attempt evidence and checkpoint
   ↓
offline reconciliation
   ↓
controlled resumption and review
```

Preserve original scoped source and exact evidence; staged, admitted, transport acknowledged, receiver processed, and independently applied are distinct.

# Scalability

No semantic limit is imposed on eligible offline reconciliation work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `OutcomeUnknown`, `DuplicateConflict`, `RevokedDestination`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `delivery_id`, `recipient_scope`, `original_event_id`, `next_attempt_basis`, `writer_epoch`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Synthetic offline record queued and local replay observed but no receipt; report unknown external outcome.

Apply [W04](../../../WEBHOOKS-ACCEPTANCE-169.md#w04) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.

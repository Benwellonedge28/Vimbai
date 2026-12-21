# Ownership

This file owns the worker binding contract for Webhooks `scheduling`. The planned target `src/scheduling/worker_binding.rs` appears in the [pinned master](../../WEBHOOKS-DESIGN.md) at source line 1184.

Exact owning design pin: [rust/crates/platform/webhooks/WEBHOOKS-DESIGN.md:1184](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/platform/webhooks/WEBHOOKS-DESIGN.md#L1184).

# Does not own

This file does not own event occurrence, business processing, permissions, cryptographic primitives, payment or ledger posting.

# Invariants

Retry the original scoped identity under configured policy; timeout requires evidence lookup where supported and cannot prove sender failure. Manual replay checks current recipient authority. For worker binding, record the scheduling fact with effective scope and source edition. A request or transport result cannot advance independent business state.

**File-specific invariant:** Owner-local read/record boundary preserves opaque supplied worker observation and scheduled-intent record references separately from actual dispatch. Distinguish supplied observation, qualified owner outcome and independent coverage; no authority, protected data or effect follows a catalogue/import.

# Integration

```text
original intent, previous attempt evidence and checkpoint
   ↓
worker binding
   ↓
controlled resumption and review
```

Preserve original scoped source and exact evidence; staged, admitted, transport acknowledged, receiver processed, and independently applied are distinct.

# Scalability

No semantic limit is imposed on eligible worker binding work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `OutcomeUnknown`, `DuplicateConflict`, `RevokedDestination`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `delivery_id`, `recipient_scope`, `original_event_id`, `next_attempt_basis`, `writer_epoch`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

Apply [W04](../../WEBHOOKS-ACCEPTANCE-169.md#w04) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.

**File-specific proposed acceptance (NotRun):** Two toy schedule descriptors have same delivery label and distinct worker-assignment reference IDs; reader does not invoke worker.

Original acceptance trace: `rust/crates/platform/webhooks/WEBHOOKS-ACCEPTANCE-169.md#w04`. This is design qualification only; execution and owner acceptance remain NotRun.

# Ownership

This file owns the recovery module surface contract for Webhooks `recovery`. The planned target `src/recovery/mod.rs` appears in the [pinned master](../../WEBHOOKS-DESIGN.md) at source line 1632.

Exact owning design pin: [rust/crates/platform/webhooks/WEBHOOKS-DESIGN.md:1632](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/platform/webhooks/WEBHOOKS-DESIGN.md#L1632).

# Does not own

This file does not own event occurrence, business processing, permissions, cryptographic primitives, payment or ledger posting.

# Invariants

Retry the original scoped identity under configured policy; timeout requires evidence lookup where supported and cannot prove sender failure. Manual replay checks current recipient authority. Expose the mapped local interfaces: `abandoned_delivery_claim.rs`, `checkpoint_recovery.rs`, `incomplete_delivery_preparation.rs`, `interrupted_dispatch.rs`, `queue_recovery.rs`, `recovery_execution_binding.rs`, `recovery_plan.rs`, `recovery_verification.rs`. Importing does not call a provider, dispatch delivery or apply effects.

**File-specific invariant:** Inert owner-local facade exposes original recovery intent, supplied checkpoint/outcome and independent source/member coverage descriptors. Import cannot execute or issue authority. Exact direct Rust child contracts: interrupted_dispatch.rs, abandoned_delivery_claim.rs, incomplete_delivery_preparation.rs, queue_recovery.rs, checkpoint_recovery.rs, recovery_plan.rs, recovery_execution_binding.rs, recovery_verification.rs. Direct owner-local child contracts: `abandoned_delivery_claim.rs.md`, `checkpoint_recovery.rs.md`, `incomplete_delivery_preparation.rs.md`, `interrupted_dispatch.rs.md`, `queue_recovery.rs.md`, `recovery_execution_binding.rs.md`, `recovery_plan.rs.md`, `recovery_verification.rs.md`.

# Integration

```text
original intent, previous attempt evidence and checkpoint
   ↓
recovery module surface
   ↓
controlled resumption and review
```

Preserve original scoped source and exact evidence; staged, admitted, transport acknowledged, receiver processed, and independently applied are distinct.

# Scalability

No semantic limit is imposed on eligible recovery module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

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

**File-specific proposed acceptance (NotRun):** Two toy recovery records share count but one lacks member result reference. Reader reports incomplete no replay.

Original acceptance trace: `rust/crates/platform/webhooks/WEBHOOKS-ACCEPTANCE-169.md#w04`. This is design qualification only; execution and owner acceptance remain NotRun.

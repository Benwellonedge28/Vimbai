# Ownership

This file owns the reconciliation module surface contract for Webhooks `reconciliation`. The planned target `src/reconciliation/mod.rs` appears in the [pinned master](../../WEBHOOKS-DESIGN.md) at source line 1600.

Exact owning design pin: [rust/crates/platform/webhooks/WEBHOOKS-DESIGN.md:1600](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/platform/webhooks/WEBHOOKS-DESIGN.md#L1600).

# Does not own

This file does not own event occurrence, business processing, permissions, cryptographic primitives, payment or ledger posting.

# Invariants

Retry the original scoped identity under configured policy; timeout requires evidence lookup where supported and cannot prove sender failure. Manual replay checks current recipient authority. Expose the mapped local interfaces: `acknowledgement_reconciliation.rs`, `delivery_state_reconciliation.rs`, `event_checkpoint_reconciliation.rs`, `incomplete_attempt.rs`, `reconciliation_result.rs`, `subscription_revision_reconciliation.rs`, `uncertain_delivery.rs`. Importing does not call a provider, dispatch delivery or apply effects.

**File-specific invariant:** Reconciliation facade exposes owner-local uncertain-delivery, incomplete-attempt and separately reported owner outcome information; import performs no attempt or action. Direct owner-local child contracts: `acknowledgement_reconciliation.rs.md`, `delivery_state_reconciliation.rs.md`, `event_checkpoint_reconciliation.rs.md`, `incomplete_attempt.rs.md`, `reconciliation_result.rs.md`, `subscription_revision_reconciliation.rs.md`, `uncertain_delivery.rs.md`.

# Integration

```text
original intent, previous attempt evidence and checkpoint
   ↓
reconciliation module surface
   ↓
controlled resumption and review
```

Preserve original scoped source and exact evidence; staged, admitted, transport acknowledged, receiver processed, and independently applied are distinct.

# Scalability

No semantic limit is imposed on eligible reconciliation module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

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

**File-specific proposed acceptance (NotRun):** Two synthetic reconciliation reports share an original intent, one transport incomplete and one acknowledgement absent; both original reports persist and no outcome is inferred.

Original acceptance trace: `rust/crates/platform/webhooks/WEBHOOKS-ACCEPTANCE-169.md#w04`. This is design qualification only; execution and owner acceptance remain NotRun.

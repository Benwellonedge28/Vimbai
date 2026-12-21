# Ownership

This file owns the recovery module surface contract for Payments `recovery`. The planned target `src/recovery/mod.rs` appears in the [pinned master](../../PAYMENTS-DESIGN.md) at source line 1978.

Exact planned location: [pinned master](../../PAYMENTS-DESIGN.md) line 1978; design only, not implementation or execution evidence.

# Does not own

This file does not own payment authorization, instructions, capture, custody, execution, refunds or settlement as external actions; it records independently observed facts only. Accounting and Ledger Services own recognition and posting.

# Invariants

Persist owned effect and original outcome atomically where qualified; offline events remain provisional. Suspend after reply loss and re-read original outcome. Do not create external effect, guess damage or repeat settlement. Expose declared child interfaces: `duplicate_operation_detection.rs`, `interrupted_accounting.rs`, `interrupted_allocation.rs`, `interrupted_payment_record.rs`, `interrupted_pos_batch.rs`, `interrupted_provider_intake.rs`, `interrupted_refund.rs`, `interrupted_settlement.rs`, `interrupted_verification.rs`, `projection_recovery_binding.rs`, `recovery_context.rs`, `recovery_evidence.rs`, `recovery_plan.rs`, `recovery_verification.rs`, `uncertain_accounting_outcome.rs`, `uncertain_provider_outcome.rs`, `uncertain_settlement_outcome.rs`. Import is inert and cannot approve or move money.

Reconciliation rule: Recovered payment observation preserves the exact earlier status and never manufactures a new settlement outcome. Exact direct child contracts: `duplicate_operation_detection.rs`, `interrupted_accounting.rs`, `interrupted_allocation.rs`, `interrupted_payment_record.rs`, `interrupted_pos_batch.rs`, `interrupted_provider_intake.rs`, `interrupted_refund.rs`, `interrupted_settlement.rs`, `interrupted_verification.rs`, `projection_recovery_binding.rs`, `recovery_context.rs`, `recovery_evidence.rs`, `recovery_plan.rs`, `recovery_verification.rs`, `uncertain_accounting_outcome.rs`, `uncertain_provider_outcome.rs`, `uncertain_settlement_outcome.rs`.

# Integration

```text
original scoped evidence operation and owner sequence
   ↓
recovery module surface
   ↓
durable payment-observation replay
```

Preserve original scoped source and exact evidence; observation, external settlement, accepted allocation and durable posting are distinct.

# Scalability

No semantic limit is imposed on eligible recovery module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `OutcomeUnknown`, `StaleRevision`, `AuthorityRevoked`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `OperationId`, `Scope`, `ExpectedRevision`, `Fence`, `OriginalPayload`, `OwnerReceipt`, `Outcome`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Synthetic observation P1 has missing final outcome after interruption; recovery shows P1 unresolved with no new record ID.

Apply [T](../../PAYMENTS-ACCEPTANCE-158.md#t) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.

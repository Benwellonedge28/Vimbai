# Ownership

This file owns the events module surface contract for Payments `events`. The planned target `src/events/mod.rs` appears in the [pinned master](../../PAYMENTS-DESIGN.md) at source line 2305.

# Does not own

This file does not own payment authorization, instructions, capture, custody, execution, refunds or settlement as external actions; it records independently observed facts only. Accounting and Ledger Services own recognition and posting.

# Invariants

Persist owned effect and original outcome atomically where qualified; offline events remain provisional. Suspend after reply loss and re-read original outcome. Do not create external effect, guess damage or repeat settlement. Expose declared child interfaces: `accounting_confirmed.rs`, `chargeback_received.rs`, `device_registered.rs`, `device_status_changed.rs`, `discrepancy_detected.rs`, `dispute_opened.rs`, `dispute_resolved.rs`, `fee_recorded.rs`, `payment_corrected.rs`, `payment_event.rs`, `payment_recorded.rs`, `payment_reversed.rs`, `payment_verified.rs`, `pos_transaction_received.rs`, `provider_event_received.rs`, `provider_event_rejected.rs`, `publication_binding.rs`, `reconciliation_completed.rs`, `refund_confirmed.rs`, `refund_observed.rs`, `settlement_confirmed.rs`, `settlement_failed.rs`, `settlement_observed.rs`. Import is inert and cannot approve or move money.

Recorded, corrected, verified and settlement event evidence retain typed state and original operation identity; event replay never advances settlement absent owner evidence.

# Integration

```text
original scoped evidence operation and owner sequence
   ↓
events module surface
   ↓
durable payment-observation replay
```

Preserve original scoped source and exact evidence; observation, external settlement, accepted allocation and durable posting are distinct.

# Scalability

No semantic limit is imposed on eligible events module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `OutcomeUnknown`, `StaleRevision`, `AuthorityRevoked`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `OperationId`, `Scope`, `ExpectedRevision`, `Fence`, `OriginalPayload`, `OwnerReceipt`, `Outcome`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): An inert payment-recorded event O1 is replayed twice after a lost acknowledgement. The evidence projection contains one recorded event and no settlement-confirmed event.

Apply [T](../../PAYMENTS-ACCEPTANCE-158.md#t) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.

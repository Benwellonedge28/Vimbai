# Ownership

This file owns the pos / transactions module surface contract for Payments `pos/transactions`. The planned target `src/pos/transactions/mod.rs` appears in the [pinned master](../../../PAYMENTS-DESIGN.md) at source line 652.

Exact repository placement verified against [pinned master](../../../PAYMENTS-DESIGN.md) line 652 for `rust/crates/domains/payments/src/pos/transactions/mod.rs`. Planned design only, not implementation evidence.

# Does not own

This file does not own payment authorization, instructions, capture, custody, execution, refunds or settlement as external actions; it records independently observed facts only. Accounting and Ledger Services own recognition and posting.

# Invariants

POS ingest, sync accepted, payment evidence, stock acceptance and posting are not the same. Never mint a journal ID, count inventory by assumed movement, or treat unknown terminal state as proof of authority. Replay scoped transaction once. Expose declared child interfaces: `adjustment_binding.rs`, `layaway_binding.rs`, `refund_binding.rs`, `return_binding.rs`, `sale_binding.rs`, `split_tender_binding.rs`, `transaction_history.rs`, `transaction_identity.rs`, `transaction_intake.rs`, `transaction_validation.rs`, `void_binding.rs`. Import is inert and cannot approve or move money.

Reconciliation rule: POS transaction record surface separates imported observation, qualified receipt and owner commitment; direct owner interfaces are exactly transaction_intake.rs, transaction_validation.rs, transaction_identity.rs, sale_binding.rs, refund_binding.rs, void_binding.rs, adjustment_binding.rs, layaway_binding.rs, return_binding.rs, split_tender_binding.rs, transaction_history.rs. Merely importing the facade has no effects.

Exact direct planned child contracts: `adjustment_binding.rs.md`, `layaway_binding.rs.md`, `refund_binding.rs.md`, `return_binding.rs.md`, `sale_binding.rs.md`, `split_tender_binding.rs.md`, `transaction_history.rs.md`, `transaction_identity.rs.md`, `transaction_intake.rs.md`, `transaction_validation.rs.md`, `void_binding.rs.md`.

# Integration

```text
qualified scoped till and offline observations
   ↓
pos / transactions module surface
   ↓
owned till evidence and independently verified consumers
```

Preserve original scoped source and exact evidence; observation, external settlement, accepted allocation and durable posting are distinct.

# Scalability

No semantic limit is imposed on eligible pos / transactions module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `DuplicateConflict`, `SessionUnqualified`, `OutcomeUnknown`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `DeviceId`, `TransactionId`, `OperationId`, `BookScope`, `SessionRef`, `Amount`, `Currency`, `SyncReceipt`, `DomainReceipt`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Two synthetic transaction observations share amount, only one links an independent receipt; reader differentiates without recording a new transaction.

Case trace: [r](../../../PAYMENTS-ACCEPTANCE-158.md#r).

Apply [R](../../../PAYMENTS-ACCEPTANCE-158.md#r) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.

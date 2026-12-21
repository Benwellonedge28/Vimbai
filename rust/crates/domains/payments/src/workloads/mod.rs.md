# Ownership

This file owns the workloads module surface contract for Payments `workloads`. The planned target `src/workloads/mod.rs` appears in the [pinned master](../../PAYMENTS-DESIGN.md) at source line 2469.

# Does not own

This file does not own payment authorization, instructions, capture, custody, execution, refunds or settlement as external actions; it records independently observed facts only. Accounting and Ledger Services own recognition and posting.

# Invariants

Persist owned effect and original outcome atomically where qualified; offline events remain provisional. Suspend after reply loss and re-read original outcome. Do not create external effect, guess damage or repeat settlement. Expose declared child interfaces: `bulk_payment_intake.rs`, `bulk_pos_intake.rs`, `bulk_provider_intake.rs`, `bulk_statement_import.rs`, `bulk_verification.rs`, `cancellation_contract.rs`, `historical_reporting_workload.rs`, `partitioning_contract.rs`, `projection_rebuild_workload.rs`, `reconciliation_workload.rs`, `resource_requirements.rs`, `settlement_batch_processing.rs`, `streaming_contract.rs`, `workload_descriptor.rs`. Import is inert and cannot approve or move money.

Read-only reporting and bulk observation import track per-source progress independently; incomplete work cannot return a completed reconciliation statement.

# Integration

```text
original scoped evidence operation and owner sequence
   ↓
workloads module surface
   ↓
durable payment-observation replay
```

Preserve original scoped source and exact evidence; observation, external settlement, accepted allocation and durable posting are distinct.

# Scalability

No semantic limit is imposed on eligible workloads module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `OutcomeUnknown`, `StaleRevision`, `AuthorityRevoked`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `OperationId`, `Scope`, `ExpectedRevision`, `Fence`, `OriginalPayload`, `OwnerReceipt`, `Outcome`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): A synthetic 501-row batch pauses at row 400 and repeats source identity R400 after restart. Evidence projection retains 400 distinct rows and incomplete continuation until remaining rows read.

Apply [T](../../PAYMENTS-ACCEPTANCE-158.md#t) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.

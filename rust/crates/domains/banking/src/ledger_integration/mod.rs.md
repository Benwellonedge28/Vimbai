# Ownership

This file owns the ledger integration module surface contract for Banking `ledger_integration`. The planned target `src/ledger_integration/mod.rs` appears in the [pinned master](../../BANKING-DESIGN.md) at source line 2274.

# Does not own

This file does not own custody, payment initiation, funds transfers, financial instruments execution, Accounting recognition, posting or external settlement. It records qualified bank observations only.

# Invariants

A bank adjustment is an evidenced proposal. Accounting owns posting intent and Ledger Services owns durable receipts. Corrections append to history and refer to originals; an accepted local adjustment does not prove posting or settlement. Expose declared child interfaces: `ledger_account_reference.rs`, `ledger_balance_reference.rs`, `ledger_entry_reference.rs`, `ledger_query_contract.rs`, `ledger_reconciliation_reference.rs`, `ledger_snapshot_reference.rs`, `ledger_transaction_reference.rs`, `operation_idempotency_reference.rs`, `posting_receipt_reference.rs`, `posting_request_reference.rs`, `reversal_request_reference.rs`. Import is inert and cannot approve or move money.

Expose original observation, candidate recognition and linked verified owner receipt as separate records.

# Integration

```text
qualified external observation and approved correction/reversal basis
   ↓
ledger integration module surface
   ↓
Accounting recognition and Ledger Services reconciliation
```

Preserve original source identity and scoped operation; provider observation, external settlement, reconciliation, and durable accounting effect are distinct.

# Scalability

No semantic limit is imposed on eligible ledger integration module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ApprovalMissing`, `PostingUnknown`, `AdjustmentConflict`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `AdjustmentId`, `OriginalEntryRef`, `SourceOwner`, `Scope`, `Currency`, `ExactDelta`, `ApprovalRef`, `PostingReceipt`, `ResultStatus`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): A verified USD4 fee without a Ledger Services receipt projects observed fee and pending posting; no journal key is fabricated.

Apply [E](../../BANKING-ACCEPTANCE-157.md#e) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.

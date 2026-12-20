<!-- Src Migration module boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns composition of the named migration module interfaces, including `ledger_link_reconciliation.rs`, `legacy_approval_evidence.rs`, `legacy_control_account.rs`, `legacy_creditor_balance.rs`, `legacy_creditor_transaction.rs`, `legacy_discount.rs`, `legacy_due_plan.rs`, `legacy_expense_category.rs`, `legacy_expense_claim.rs`, `legacy_expense_status.rs`, `legacy_fifo_allocation.rs`, `legacy_reconciliation_tolerance.rs`, `legacy_record_limit.rs`, `legacy_refund.rs`, `legacy_transaction_type.rs`, `legacy_undated_transaction.rs`, `migration_receipt.rs`, `migration_validation.rs`. The pinned owner design declares `src/migration/mod.rs` at line 2720.

# Does not own

This file does not own another crate’s authority, runtime effects from module import, or implementation of its child modules.

# Invariants

Unknown durable outcomes resolve by original request; no new financial effect by retry. Compare exact original supplier and source references before migration and match; equal totals cannot certify alignment. Offline approvals remain provisional. Expose declared child interfaces: `ledger_link_reconciliation.rs`, `legacy_approval_evidence.rs`, `legacy_control_account.rs`, `legacy_creditor_balance.rs`, `legacy_creditor_transaction.rs`, `legacy_discount.rs`, `legacy_due_plan.rs`, `legacy_expense_category.rs`, `legacy_expense_claim.rs`, `legacy_expense_status.rs`, `legacy_fifo_allocation.rs`, `legacy_reconciliation_tolerance.rs`, `legacy_record_limit.rs`, `legacy_refund.rs`, `legacy_transaction_type.rs`, `legacy_undated_transaction.rs`, `migration_receipt.rs`, `migration_validation.rs`. Import is inert and cannot approve or move money. Expose each previously verified child interface only in its declared role: `ledger_link_reconciliation.rs`, `legacy_approval_evidence.rs`, `legacy_control_account.rs`, `legacy_creditor_balance.rs`, `legacy_creditor_transaction.rs`, `legacy_discount.rs`, `legacy_due_plan.rs`, `legacy_expense_category.rs`, `legacy_expense_claim.rs`, `legacy_expense_status.rs`, `legacy_fifo_allocation.rs`, `legacy_reconciliation_tolerance.rs`, `legacy_record_limit.rs`, `legacy_refund.rs`, `legacy_transaction_type.rs`, `legacy_undated_transaction.rs`, `migration_receipt.rs`, `migration_validation.rs`. Importing the group dispatches no work.

# Integration

~~~text
original operation and authoritative line/snapshot evidence
   ↓
Src Migration module boundary
   ↓
recovered observations and safe migration
~~~

# Scalability

No semantic limit is imposed on eligible migration module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `OutcomeUnknown`, `RevisionConflict`, `MigrationBlocked`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `OperationId`, `Scope`, `ExpectedRevision`, `Fence`, `SnapshotId`, `SourceRef`, `OwnerReceipt`, `Outcome`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. Apply an allocation, lose its reply, then recover the original receipt once. A migration whose balances agree but creditor IDs swapped must stay blocked. In a synthetic composition fixture, import each previously qualified child (`ledger_link_reconciliation.rs`, `legacy_approval_evidence.rs`, `legacy_control_account.rs`, `legacy_creditor_balance.rs`, `legacy_creditor_transaction.rs`, `legacy_discount.rs`, `legacy_due_plan.rs`, `legacy_expense_category.rs`, `legacy_expense_claim.rs`, `legacy_expense_status.rs`, `legacy_fifo_allocation.rs`, `legacy_reconciliation_tolerance.rs`, `legacy_record_limit.rs`, `legacy_refund.rs`, `legacy_transaction_type.rs`, `legacy_undated_transaction.rs`, `migration_receipt.rs`, `migration_validation.rs`) from the owner module and compare its typed scope with the declared evidence. A child missing or from an incompatible scope must not silently reappear via a sibling export. Observe no service calls or owner writes when importing this module.

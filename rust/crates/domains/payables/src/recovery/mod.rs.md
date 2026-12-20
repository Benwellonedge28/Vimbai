<!-- Src Recovery interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `duplicate_operation_detection.rs`, `interrupted_allocation.rs`, `interrupted_batch_operation.rs`, `interrupted_expense_approval.rs`, `interrupted_invoice_intake.rs`, `interrupted_matching.rs`, `interrupted_obligation_creation.rs`, `interrupted_recognition.rs`, `interrupted_recurring_occurrence.rs`, `interrupted_settlement.rs`, `projection_recovery_binding.rs`, `reconciliation_plan.rs`, `recovery_context.rs`, `recovery_evidence.rs`, `recovery_verification.rs`, `uncertain_accounting_outcome.rs`, `uncertain_settlement_outcome.rs`. The pinned owner design declares `src/recovery/mod.rs` at line 2259.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Unknown durable outcomes resolve by original request; no new financial effect by retry. Compare exact original supplier and source references before migration and match; equal totals cannot certify alignment. Offline approvals remain provisional. Expose declared child interfaces: `duplicate_operation_detection.rs`, `interrupted_allocation.rs`, `interrupted_batch_operation.rs`, `interrupted_expense_approval.rs`, `interrupted_invoice_intake.rs`, `interrupted_matching.rs`, `interrupted_obligation_creation.rs`, `interrupted_recognition.rs`, `interrupted_recurring_occurrence.rs`, `interrupted_settlement.rs`, `projection_recovery_binding.rs`, `reconciliation_plan.rs`, `recovery_context.rs`, `recovery_evidence.rs`, `recovery_verification.rs`, `uncertain_accounting_outcome.rs`, `uncertain_settlement_outcome.rs`. Import is inert and cannot approve or move money. Verify the declared composition of these previously qualified child contracts: `duplicate_operation_detection.rs`, `interrupted_allocation.rs`, `interrupted_batch_operation.rs`, `interrupted_expense_approval.rs`, `interrupted_invoice_intake.rs`, `interrupted_matching.rs`, `interrupted_obligation_creation.rs`, `interrupted_recognition.rs`, `interrupted_recurring_occurrence.rs`, `interrupted_settlement.rs`, `projection_recovery_binding.rs`, `reconciliation_plan.rs`, `recovery_context.rs`, `recovery_evidence.rs`, `recovery_verification.rs`, `uncertain_accounting_outcome.rs`, `uncertain_settlement_outcome.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
original operation and authoritative line/snapshot evidence
   ↓
Src Recovery interface composition
   ↓
recovered observations and safe migration
~~~

# Scalability

No semantic limit is imposed on eligible recovery module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `OutcomeUnknown`, `RevisionConflict`, `MigrationBlocked`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `OperationId`, `Scope`, `ExpectedRevision`, `Fence`, `SnapshotId`, `SourceRef`, `OwnerReceipt`, `Outcome`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. Apply an allocation, lose its reply, then recover the original receipt once. A migration whose balances agree but creditor IDs swapped must stay blocked. For this module, compare closure over `duplicate_operation_detection.rs`, `interrupted_allocation.rs`, `interrupted_batch_operation.rs`, `interrupted_expense_approval.rs`, `interrupted_invoice_intake.rs`, `interrupted_matching.rs`, `interrupted_obligation_creation.rs`, `interrupted_recognition.rs`, `interrupted_recurring_occurrence.rs`, `interrupted_settlement.rs`, `projection_recovery_binding.rs`, `reconciliation_plan.rs`, `recovery_context.rs`, `recovery_evidence.rs`, `recovery_verification.rs`, `uncertain_accounting_outcome.rs`, `uncertain_settlement_outcome.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.

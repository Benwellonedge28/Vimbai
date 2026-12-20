<!-- Src Events interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `allocation_completed.rs`, `allocation_reversed.rs`, `credit_applied.rs`, `creditor_registered.rs`, `dispute_opened.rs`, `dispute_resolved.rs`, `expense_approved.rs`, `expense_rejected.rs`, `expense_submitted.rs`, `invoice_matched.rs`, `invoice_received.rs`, `invoice_validated.rs`, `matching_exception_detected.rs`, `obligation_created.rs`, `obligation_overdue.rs`, `obligation_recognised.rs`, `obligation_settled.rs`, `payable_event.rs`, `payment_hold_created.rs`, `payment_hold_released.rs`, `payment_proposed.rs`, `publication_binding.rs`, `reconciliation_completed.rs`, `reimbursement_recognised.rs`, `settlement_confirmed.rs`. The pinned owner design declares `src/events/mod.rs` at line 2615.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Unknown durable outcomes resolve by original request; no new financial effect by retry. Compare exact original supplier and source references before migration and match; equal totals cannot certify alignment. Offline approvals remain provisional. Expose declared child interfaces: `allocation_completed.rs`, `allocation_reversed.rs`, `credit_applied.rs`, `creditor_registered.rs`, `dispute_opened.rs`, `dispute_resolved.rs`, `expense_approved.rs`, `expense_rejected.rs`, `expense_submitted.rs`, `invoice_matched.rs`, `invoice_received.rs`, `invoice_validated.rs`, `matching_exception_detected.rs`, `obligation_created.rs`, `obligation_overdue.rs`, `obligation_recognised.rs`, `obligation_settled.rs`, `payable_event.rs`, `payment_hold_created.rs`, `payment_hold_released.rs`, `payment_proposed.rs`, `publication_binding.rs`, `reconciliation_completed.rs`, `reimbursement_recognised.rs`, `settlement_confirmed.rs`. Import is inert and cannot approve or move money. Verify the declared composition of these previously qualified child contracts: `allocation_completed.rs`, `allocation_reversed.rs`, `credit_applied.rs`, `creditor_registered.rs`, `dispute_opened.rs`, `dispute_resolved.rs`, `expense_approved.rs`, `expense_rejected.rs`, `expense_submitted.rs`, `invoice_matched.rs`, `invoice_received.rs`, `invoice_validated.rs`, `matching_exception_detected.rs`, `obligation_created.rs`, `obligation_overdue.rs`, `obligation_recognised.rs`, `obligation_settled.rs`, `payable_event.rs`, `payment_hold_created.rs`, `payment_hold_released.rs`, `payment_proposed.rs`, `publication_binding.rs`, `reconciliation_completed.rs`, `reimbursement_recognised.rs`, `settlement_confirmed.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
original operation and authoritative line/snapshot evidence
   ↓
Src Events interface composition
   ↓
recovered observations and safe migration
~~~

# Scalability

No semantic limit is imposed on eligible events module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `OutcomeUnknown`, `RevisionConflict`, `MigrationBlocked`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `OperationId`, `Scope`, `ExpectedRevision`, `Fence`, `SnapshotId`, `SourceRef`, `OwnerReceipt`, `Outcome`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. Apply an allocation, lose its reply, then recover the original receipt once. A migration whose balances agree but creditor IDs swapped must stay blocked. For this module, compare closure over `allocation_completed.rs`, `allocation_reversed.rs`, `credit_applied.rs`, `creditor_registered.rs`, `dispute_opened.rs`, `dispute_resolved.rs`, `expense_approved.rs`, `expense_rejected.rs`, `expense_submitted.rs`, `invoice_matched.rs`, `invoice_received.rs`, `invoice_validated.rs`, `matching_exception_detected.rs`, `obligation_created.rs`, `obligation_overdue.rs`, `obligation_recognised.rs`, `obligation_settled.rs`, `payable_event.rs`, `payment_hold_created.rs`, `payment_hold_released.rs`, `payment_proposed.rs`, `publication_binding.rs`, `reconciliation_completed.rs`, `reimbursement_recognised.rs`, `settlement_confirmed.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.

<!-- Src Concurrency composition boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns the src concurrency module surface and declared child composition, including `advance_application_guard.rs`, `allocation_capacity_guard.rs`, `batch_operation_guard.rs`, `conflict_classification.rs`, `credit_application_guard.rs`, `duplicate_invoice_guard.rs`, `expected_version.rs`, `expense_approval_guard.rs`, `obligation_version_guard.rs`, `open_item_guard.rs`, `operation_identity.rs`, `reconciliation_binding.rs`, `recurring_occurrence_guard.rs`. The pinned owner design declares `src/concurrency/mod.rs` at line 2201.

# Does not own

This file does not own reinterpreting child records, system-wide authority, or external effects on import.

# Invariants

Unknown durable outcomes resolve by original request; no new financial effect by retry. Compare exact original supplier and source references before migration and match; equal totals cannot certify alignment. Offline approvals remain provisional. Expose declared child interfaces: `advance_application_guard.rs`, `allocation_capacity_guard.rs`, `batch_operation_guard.rs`, `conflict_classification.rs`, `credit_application_guard.rs`, `duplicate_invoice_guard.rs`, `expected_version.rs`, `expense_approval_guard.rs`, `obligation_version_guard.rs`, `open_item_guard.rs`, `operation_identity.rs`, `payment_hold_guard.rs`, `reconciliation_binding.rs`, `recurring_occurrence_guard.rs`, `settlement_reservation_guard.rs`. Import is inert and cannot approve or move money. Keep the previously verified interfaces `advance_application_guard.rs`, `allocation_capacity_guard.rs`, `batch_operation_guard.rs`, `conflict_classification.rs`, `credit_application_guard.rs`, `duplicate_invoice_guard.rs`, `expected_version.rs`, `expense_approval_guard.rs`, `obligation_version_guard.rs`, `open_item_guard.rs`, `operation_identity.rs`, `reconciliation_binding.rs`, `recurring_occurrence_guard.rs` in their declared ownership scopes. Composition does not itself apply a business effect.

# Integration

~~~text
original operation and authoritative line/snapshot evidence
   ↓
Src Concurrency composition boundary
   ↓
recovered observations and safe migration
~~~

# Scalability

No semantic limit is imposed on eligible concurrency module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `OutcomeUnknown`, `RevisionConflict`, `MigrationBlocked`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `OperationId`, `Scope`, `ExpectedRevision`, `Fence`, `SnapshotId`, `SourceRef`, `OwnerReceipt`, `Outcome`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. Apply an allocation, lose its reply, then recover the original receipt once. A migration whose balances agree but creditor IDs swapped must stay blocked. Exercise the composition with the verified neighboring interfaces `advance_application_guard.rs`, `allocation_capacity_guard.rs`, `batch_operation_guard.rs`, `conflict_classification.rs`, `credit_application_guard.rs`, `duplicate_invoice_guard.rs`, `expected_version.rs`, `expense_approval_guard.rs`, `obligation_version_guard.rs`, `open_item_guard.rs`, `operation_identity.rs`, `reconciliation_binding.rs`, `recurring_occurrence_guard.rs`. Omit one required child from the synthetic manifest to verify explicit incomplete composition; the remaining children must preserve their own contracts and no external effect occurs.

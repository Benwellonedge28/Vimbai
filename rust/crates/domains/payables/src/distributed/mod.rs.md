<!-- Src Distributed interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `allocation_authority.rs`, `authority_epoch_binding.rs`, `conflicting_obligation.rs`, `conflicting_settlement.rs`, `creditor_authority_binding.rs`, `cross_entity_reconciliation.rs`, `delegated_operation.rs`, `distributed_context.rs`, `distributed_invoice_identity.rs`, `duplicate_operation_detection.rs`, `federation_binding.rs`, `obligation_authority_scope.rs`, `partition_context.rs`, `settlement_reservation_binding.rs`, `shared_obligation_reference.rs`. The pinned owner design declares `src/distributed/mod.rs` at line 2163.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Unknown durable outcomes resolve by original request; no new financial effect by retry. Compare exact original supplier and source references before migration and match; equal totals cannot certify alignment. Offline approvals remain provisional. Expose declared child interfaces: `allocation_authority.rs`, `authority_epoch_binding.rs`, `conflicting_obligation.rs`, `conflicting_settlement.rs`, `creditor_authority_binding.rs`, `cross_entity_reconciliation.rs`, `delegated_operation.rs`, `distributed_context.rs`, `distributed_invoice_identity.rs`, `duplicate_operation_detection.rs`, `federation_binding.rs`, `obligation_authority_scope.rs`, `partition_context.rs`, `settlement_reservation_binding.rs`, `shared_obligation_reference.rs`. Import is inert and cannot approve or move money. Verify the declared composition of these previously qualified child contracts: `allocation_authority.rs`, `authority_epoch_binding.rs`, `conflicting_obligation.rs`, `conflicting_settlement.rs`, `creditor_authority_binding.rs`, `cross_entity_reconciliation.rs`, `delegated_operation.rs`, `distributed_context.rs`, `distributed_invoice_identity.rs`, `duplicate_operation_detection.rs`, `federation_binding.rs`, `obligation_authority_scope.rs`, `partition_context.rs`, `settlement_reservation_binding.rs`, `shared_obligation_reference.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
original operation and authoritative line/snapshot evidence
   ↓
Src Distributed interface composition
   ↓
recovered observations and safe migration
~~~

# Scalability

No semantic limit is imposed on eligible distributed module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `OutcomeUnknown`, `RevisionConflict`, `MigrationBlocked`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `OperationId`, `Scope`, `ExpectedRevision`, `Fence`, `SnapshotId`, `SourceRef`, `OwnerReceipt`, `Outcome`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. Apply an allocation, lose its reply, then recover the original receipt once. A migration whose balances agree but creditor IDs swapped must stay blocked. For this module, compare closure over `allocation_authority.rs`, `authority_epoch_binding.rs`, `conflicting_obligation.rs`, `conflicting_settlement.rs`, `creditor_authority_binding.rs`, `cross_entity_reconciliation.rs`, `delegated_operation.rs`, `distributed_context.rs`, `distributed_invoice_identity.rs`, `duplicate_operation_detection.rs`, `federation_binding.rs`, `obligation_authority_scope.rs`, `partition_context.rs`, `settlement_reservation_binding.rs`, `shared_obligation_reference.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.

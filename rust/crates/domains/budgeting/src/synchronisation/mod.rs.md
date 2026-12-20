<!-- Src Synchronisation interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `actual_snapshot_change.rs`, `allocation_change.rs`, `allocation_conflict.rs`, `appropriation_partition.rs`, `approval_conflict.rs`, `budget_change.rs`, `budget_line_change.rs`, `budget_partition.rs`, `budget_sync_contract.rs`, `commitment_change.rs`, `concurrent_revision_conflict.rs`, `cross_organisation_allocation.rs`, `distributed_control_reference.rs`, `distributed_evidence.rs`, `federated_authority_reference.rs`, `federated_budget_context.rs`, `federated_budget_summary.rs`, `federated_evidence_reference.rs`, `federation_conflict.rs`, `forecast_change.rs`, `forecast_execution_partition.rs`, `organisation_partition.rs`, `participating_organisation.rs`, `partition_recovery.rs`, `planning_execution_partition.rs`, `shared_programme_budget.rs`, `synchronisation_evidence.rs`, `worker_ownership_reference.rs`. The pinned owner design declares `src/synchronisation/mod.rs` at line 2750.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Atomic amount change and idempotent outcome are required. Provisional offline requests do not spend usable authority; sync ACK is not commit. Resolve unknown outcome by original ID before retry, and use scoped revisions/consistent snapshots. Expose declared child interfaces: `actual_snapshot_change.rs`, `allocation_change.rs`, `allocation_conflict.rs`, `appropriation_partition.rs`, `approval_conflict.rs`, `budget_change.rs`, `budget_line_change.rs`, `budget_partition.rs`, `budget_sync_contract.rs`, `commitment_change.rs`, `concurrent_revision_conflict.rs`, `cross_organisation_allocation.rs`, `distributed_control_reference.rs`, `distributed_evidence.rs`, `federated_authority_reference.rs`, `federated_budget_context.rs`, `federated_budget_summary.rs`, `federated_evidence_reference.rs`, `federation_conflict.rs`, `forecast_change.rs`, `forecast_execution_partition.rs`, `organisation_partition.rs`, `participating_organisation.rs`, `partition_recovery.rs`, `planning_execution_partition.rs`, `shared_programme_budget.rs`, `synchronisation_evidence.rs`, `worker_ownership_reference.rs`. Importing them does not authorize a mutation. Verify the declared composition of these previously qualified child contracts: `actual_snapshot_change.rs`, `allocation_change.rs`, `allocation_conflict.rs`, `appropriation_partition.rs`, `approval_conflict.rs`, `budget_change.rs`, `budget_line_change.rs`, `budget_partition.rs`, `budget_sync_contract.rs`, `commitment_change.rs`, `concurrent_revision_conflict.rs`, `cross_organisation_allocation.rs`, `distributed_control_reference.rs`, `distributed_evidence.rs`, `federated_authority_reference.rs`, `federated_budget_context.rs`, `federated_budget_summary.rs`, `federated_evidence_reference.rs`, `federation_conflict.rs`, `forecast_change.rs`, `forecast_execution_partition.rs`, `organisation_partition.rs`, `participating_organisation.rs`, `partition_recovery.rs`, `planning_execution_partition.rs`, `shared_programme_budget.rs`, `synchronisation_evidence.rs`, `worker_ownership_reference.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
original scoped operation and qualified owner receipts
   ↓
Src Synchronisation interface composition
   ↓
durable control records and projections
~~~

# Scalability

No semantic limit is imposed on eligible synchronisation module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `OutcomeUnknown`, `RevisionConflict`, `AuthorityRevoked`, `BudgetExceeded`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `OperationId`, `Scope`, `ExpectedRevision`, `OwnerSequence`, `Fence`, `Watermark`, `CommitReceipt`, `Outcome`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. Two concurrent USD 60 reservations against USD 100 cannot both succeed. Commit one then lose its reply; resolving the original ID returns one receipt and does not apply again. For this module, compare closure over `actual_snapshot_change.rs`, `allocation_change.rs`, `allocation_conflict.rs`, `appropriation_partition.rs`, `approval_conflict.rs`, `budget_change.rs`, `budget_line_change.rs`, `budget_partition.rs`, `budget_sync_contract.rs`, `commitment_change.rs`, `concurrent_revision_conflict.rs`, `cross_organisation_allocation.rs`, `distributed_control_reference.rs`, `distributed_evidence.rs`, `federated_authority_reference.rs`, `federated_budget_context.rs`, `federated_budget_summary.rs`, `federated_evidence_reference.rs`, `federation_conflict.rs`, `forecast_change.rs`, `forecast_execution_partition.rs`, `organisation_partition.rs`, `participating_organisation.rs`, `partition_recovery.rs`, `planning_execution_partition.rs`, `shared_programme_budget.rs`, `synchronisation_evidence.rs`, `worker_ownership_reference.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.

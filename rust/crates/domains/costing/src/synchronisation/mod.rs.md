<!-- Src Synchronisation interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `allocation_change.rs`, `allocation_execution_partition.rs`, `concurrent_revision_conflict.rs`, `cost_centre_partition.rs`, `cost_model_change.rs`, `cost_object_partition.rs`, `cost_rate_change.rs`, `cost_record_change.rs`, `cost_snapshot_change.rs`, `costing_sync_contract.rs`, `cross_organisation_cost_reference.rs`, `distributed_cost_accumulation.rs`, `duplicate_source_conflict.rs`, `federated_cost_snapshot.rs`, `federated_costing_context.rs`, `federation_reconciliation.rs`, `organisation_partition.rs`, `participating_organisation.rs`, `partition_reconciliation.rs`, `partition_recovery.rs`, `selective_cost_disclosure.rs`, `shared_cost_model_reference.rs`, `synchronisation_evidence.rs`. The pinned owner design declares `src/synchronisation/mod.rs` at line 3086.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Write effects/idempotency outcome atomically when the adapter qualifies; a missing reply is OutcomeUnknown until queried by original ID. Offline changes stay provisional until accepted with current authority; replica acknowledgement is not a domain commit. Declare only these mapped child interfaces: `allocation_change.rs`, `allocation_execution_partition.rs`, `concurrent_revision_conflict.rs`, `cost_centre_partition.rs`, `cost_model_change.rs`, `cost_object_partition.rs`, `cost_rate_change.rs`, `cost_record_change.rs`, `cost_snapshot_change.rs`, `costing_sync_contract.rs`, `cross_organisation_cost_reference.rs`, `distributed_cost_accumulation.rs`, `duplicate_source_conflict.rs`, `federated_cost_snapshot.rs`, `federated_costing_context.rs`, `federation_reconciliation.rs`, `organisation_partition.rs`, `participating_organisation.rs`, `partition_reconciliation.rs`, `partition_recovery.rs`, `selective_cost_disclosure.rs`, `shared_cost_model_reference.rs`, `synchronisation_evidence.rs`. Registration does not execute work. Verify the declared composition of these previously qualified child contracts: `allocation_change.rs`, `allocation_execution_partition.rs`, `concurrent_revision_conflict.rs`, `cost_centre_partition.rs`, `cost_model_change.rs`, `cost_object_partition.rs`, `cost_rate_change.rs`, `cost_record_change.rs`, `cost_snapshot_change.rs`, `costing_sync_contract.rs`, `cross_organisation_cost_reference.rs`, `distributed_cost_accumulation.rs`, `duplicate_source_conflict.rs`, `federated_cost_snapshot.rs`, `federated_costing_context.rs`, `federation_reconciliation.rs`, `organisation_partition.rs`, `participating_organisation.rs`, `partition_reconciliation.rs`, `partition_recovery.rs`, `selective_cost_disclosure.rs`, `shared_cost_model_reference.rs`, `synchronisation_evidence.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
scoped original operation and approved actor
   ↓
Src Synchronisation interface composition
   ↓
durable costing and sync owner
~~~

# Scalability

No semantic limit is imposed on legitimate synchronisation module surface inputs. Use admitted bounded work, deterministic continuations for large scopes, and explicit incomplete status when progress stops.

# Determinism

Pin tenant, Book, currency, method and source revisions before execution. Order equal candidates by stable scoped IDs; use an explicit, invariant-preserving tie rule for residuals rather than iteration order.

# Resource safety

Use safe Rust, checked exact arithmetic via owners, operational budgets and redacted evidence. Release write guards before remote lookups; cooperative cancellation must not discard committed effects.

# Errors

`VersionConflict`, `OutcomeUnknown`, `AccessRevoked`, `BudgetExceeded`, `BudgetExceeded` are typed where applicable. Never convert missing source, ambiguity, unknown commit or a resource ceiling into a verified zero or success.

# Serialization

Version `OperationId`, `BookId`, `ExpectedRevision`, `SourceRevision`, `CommitSequence`, `Outcome`, `Cursor`. Carry exact Money as an accepted lossless format and preserve explicit currency, measurements and nullable status. Distinguish absent, unknown, invalid and measured zero.

# Testing

**Proposed; NotRun.** NotRun. Commit source capture, lose response, then retry original ID. The previous receipt returns once; changed payload under same ID conflicts. A revoked writer cannot finalize provisional offline work. For this module, compare closure over `allocation_change.rs`, `allocation_execution_partition.rs`, `concurrent_revision_conflict.rs`, `cost_centre_partition.rs`, `cost_model_change.rs`, `cost_object_partition.rs`, `cost_rate_change.rs`, `cost_record_change.rs`, `cost_snapshot_change.rs`, `costing_sync_contract.rs`, `cross_organisation_cost_reference.rs`, `distributed_cost_accumulation.rs`, `duplicate_source_conflict.rs`, `federated_cost_snapshot.rs`, `federated_costing_context.rs`, `federation_reconciliation.rs`, `organisation_partition.rs`, `participating_organisation.rs`, `partition_reconciliation.rs`, `partition_recovery.rs`, `selective_cost_disclosure.rs`, `shared_cost_model_reference.rs`, `synchronisation_evidence.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.

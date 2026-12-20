<!-- Src Synchronisation interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `assessment_change.rs`, `assessment_execution_partition.rs`, `compliance_sync_contract.rs`, `concurrent_revision_conflict.rs`, `consent_change.rs`, `consent_conflict.rs`, `control_change.rs`, `cross_organisation_obligation.rs`, `distributed_evidence.rs`, `evidence_change.rs`, `federated_assessment_reference.rs`, `federated_compliance_context.rs`, `federated_evidence_reference.rs`, `federation_conflict.rs`, `jurisdiction_partition.rs`, `monitoring_execution_partition.rs`, `obligation_change.rs`, `obligation_partition.rs`, `organisation_partition.rs`, `participating_organisation.rs`, `partition_recovery.rs`, `regulation_change.rs`, `regulatory_version_conflict.rs`, `remediation_change.rs`, `selective_disclosure.rs`, `shared_framework_reference.rs`, `synchronisation_evidence.rs`, `worker_authority_reference.rs`. The pinned owner design declares `src/synchronisation/mod.rs` at line 2863.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Atomic owned effects and outcomes when supported; unknown uses original operation lookup. Offline grant cannot survive revocation. Verify snapshot record lineage and exact scope before cutover; equal counts and checksum validity alone cannot qualify history. Expose mapped local interfaces: `assessment_change.rs`, `assessment_execution_partition.rs`, `compliance_sync_contract.rs`, `concurrent_revision_conflict.rs`, `consent_change.rs`, `consent_conflict.rs`, `control_change.rs`, `cross_organisation_obligation.rs`, `distributed_evidence.rs`, `evidence_change.rs`, `federated_assessment_reference.rs`, `federated_compliance_context.rs`, `federated_evidence_reference.rs`, `federation_conflict.rs`, `jurisdiction_partition.rs`, `monitoring_execution_partition.rs`, `obligation_change.rs`, `obligation_partition.rs`, `organisation_partition.rs`, `participating_organisation.rs`, `partition_recovery.rs`, `regulation_change.rs`, `regulatory_version_conflict.rs`, `remediation_change.rs`, `selective_disclosure.rs`, `shared_framework_reference.rs`, `synchronisation_evidence.rs`, `worker_authority_reference.rs`. Importing them does not activate policy or perform an external action. Verify the declared composition of these previously qualified child contracts: `assessment_change.rs`, `assessment_execution_partition.rs`, `compliance_sync_contract.rs`, `concurrent_revision_conflict.rs`, `consent_change.rs`, `consent_conflict.rs`, `control_change.rs`, `cross_organisation_obligation.rs`, `distributed_evidence.rs`, `evidence_change.rs`, `federated_assessment_reference.rs`, `federated_compliance_context.rs`, `federated_evidence_reference.rs`, `federation_conflict.rs`, `jurisdiction_partition.rs`, `monitoring_execution_partition.rs`, `obligation_change.rs`, `obligation_partition.rs`, `organisation_partition.rs`, `participating_organisation.rs`, `partition_recovery.rs`, `regulation_change.rs`, `regulatory_version_conflict.rs`, `remediation_change.rs`, `selective_disclosure.rs`, `shared_framework_reference.rs`, `synchronisation_evidence.rs`, `worker_authority_reference.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
original scoped operation and qualified durable receipts
   ↓
Src Synchronisation interface composition
   ↓
recoverable assessments and migration
~~~

# Scalability

No semantic limit is imposed on eligible synchronisation module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `OutcomeUnknown`, `AuthorityRevoked`, `MigrationBlocked`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `OperationId`, `Scope`, `Fence`, `RecordRevision`, `SourceRef`, `EvidenceReceipt`, `SnapshotId`, `MappingEdition`, `Outcome`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. An authorized case update commits, reply lost; recover same result once. Changed source lineage with equal counts blocks migration and no closed case is silently rewritten. For this module, compare closure over `assessment_change.rs`, `assessment_execution_partition.rs`, `compliance_sync_contract.rs`, `concurrent_revision_conflict.rs`, `consent_change.rs`, `consent_conflict.rs`, `control_change.rs`, `cross_organisation_obligation.rs`, `distributed_evidence.rs`, `evidence_change.rs`, `federated_assessment_reference.rs`, `federated_compliance_context.rs`, `federated_evidence_reference.rs`, `federation_conflict.rs`, `jurisdiction_partition.rs`, `monitoring_execution_partition.rs`, `obligation_change.rs`, `obligation_partition.rs`, `organisation_partition.rs`, `participating_organisation.rs`, `partition_recovery.rs`, `regulation_change.rs`, `regulatory_version_conflict.rs`, `remediation_change.rs`, `selective_disclosure.rs`, `shared_framework_reference.rs`, `synchronisation_evidence.rs`, `worker_authority_reference.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.

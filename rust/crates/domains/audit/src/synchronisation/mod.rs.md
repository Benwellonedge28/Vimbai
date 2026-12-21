<!-- Src Synchronisation interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `cross_organisation_authorisation.rs`, `engagement_change.rs`, `evidence_change.rs`, `evidence_conflict.rs`, `external_auditor_reference.rs`, `federated_engagement.rs`, `federated_evidence_reference.rs`, `federation_evidence.rs`, `finding_change.rs`, `incomplete_participation.rs`, `independent_checkpoint_reference.rs`, `participating_scope.rs`, `revision_conflict.rs`, `sequence_reconciliation.rs`, `synchronisation_contract.rs`, `synchronisation_evidence.rs`, `verification_package.rs`, `working_paper_change.rs`. The pinned owner design declares `src/synchronisation/mod.rs` at line 3414.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Separate provisional, accepted, applied and independently verified. Commit effect and outcome together when persistence qualifies. Lost reply must resolve using original scoped ID, never assert success or invent a new operation. Expose only the mapped child interfaces from this root: `cross_organisation_authorisation.rs`, `engagement_change.rs`, `evidence_change.rs`, `evidence_conflict.rs`, `external_auditor_reference.rs`, `federated_engagement.rs`, `federated_evidence_reference.rs`, `federation_evidence.rs`, `finding_change.rs`, `incomplete_participation.rs`, `independent_checkpoint_reference.rs`, `participating_scope.rs`, `revision_conflict.rs`, `sequence_reconciliation.rs`, `synchronisation_contract.rs`, `synchronisation_evidence.rs`, `verification_package.rs`, `working_paper_change.rs`. Importing them does not create an engagement or grant authority. Verify the declared composition of these previously qualified child contracts: `cross_organisation_authorisation.rs`, `engagement_change.rs`, `evidence_change.rs`, `evidence_conflict.rs`, `external_auditor_reference.rs`, `federated_engagement.rs`, `federated_evidence_reference.rs`, `federation_evidence.rs`, `finding_change.rs`, `incomplete_participation.rs`, `independent_checkpoint_reference.rs`, `participating_scope.rs`, `revision_conflict.rs`, `sequence_reconciliation.rs`, `synchronisation_contract.rs`, `synchronisation_evidence.rs`, `verification_package.rs`, `working_paper_change.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
original scoped operation and isolated work
   ↓
Src Synchronisation interface composition
   ↓
authoritative Audit persistence and sync owners
~~~

# Scalability

No semantic limit is imposed on eligible synchronisation module surface inputs. Apply explicit budgets and snapshot-scoped cursors, report incomplete coverage, and never silently truncate an assurance result.

# Determinism

Pin scope, criteria and source revision; retain authoritative record times separately from asserted effective dates. Use stable scoped ordering and record method edition and seed where selection applies.

# Resource safety

Use safe Rust and cooperative cancellation, bounded collection/export resources, isolated fixtures and protected evidence references. Release local guards before owner lookups; secrets or private evidence must not leak through diagnostics.

# Errors

Return `OutcomeUnknown`, `RevisionConflict`, `AuthorityRevoked`, `RestoreBlocked`, `BudgetExceeded` as applicable. Missing owner evidence, rejected authority and unknown state cannot become a pass.

# Serialization

Version `OperationId`, `Scope`, `ExpectedRevision`, `CommitReceipt`, `SyncStatus`, `Cursor`, `Outcome`. Use lossless exact amount/currency, explicit time basis, original scoped identity and evidence status when applicable. Serialize references instead of confidential source material unless the destination is specifically qualified.

# Testing

**Proposed; NotRun.** NotRun. Commit evidence collection, lose response and resume from original operation. The same receipt and one evidence link return. Revoking scope before reconnect blocks finalizing later provisional work. For this module, compare closure over `cross_organisation_authorisation.rs`, `engagement_change.rs`, `evidence_change.rs`, `evidence_conflict.rs`, `external_auditor_reference.rs`, `federated_engagement.rs`, `federated_evidence_reference.rs`, `federation_evidence.rs`, `finding_change.rs`, `incomplete_participation.rs`, `independent_checkpoint_reference.rs`, `participating_scope.rs`, `revision_conflict.rs`, `sequence_reconciliation.rs`, `synchronisation_contract.rs`, `synchronisation_evidence.rs`, `verification_package.rs`, `working_paper_change.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.

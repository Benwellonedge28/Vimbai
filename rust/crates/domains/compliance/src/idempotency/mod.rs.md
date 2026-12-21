<!-- Src Idempotency interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `assessment_operation_identity.rs`, `compliance_operation_identity.rs`, `conflicting_payload.rs`, `consent_operation_identity.rs`, `control_test_operation_identity.rs`, `duplicate_request.rs`, `evidence_reconciliation.rs`, `external_receipt_lookup.rs`, `interrupted_assessment.rs`, `interrupted_consent_update.rs`, `interrupted_control_test.rs`, `interrupted_privacy_request.rs`, `interrupted_remediation.rs`, `operation_receipt.rs`, `privacy_request_operation_identity.rs`, `recovery_checkpoint.rs`, `recovery_evidence.rs`, `remediation_operation_identity.rs`, `submission_operation_identity.rs`, `uncertain_submission.rs`. The pinned owner design declares `src/idempotency/mod.rs` at line 2777.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Atomic owned effects and outcomes when supported; unknown uses original operation lookup. Offline grant cannot survive revocation. Verify snapshot record lineage and exact scope before cutover; equal counts and checksum validity alone cannot qualify history. Expose mapped local interfaces: `assessment_operation_identity.rs`, `compliance_operation_identity.rs`, `conflicting_payload.rs`, `consent_operation_identity.rs`, `control_test_operation_identity.rs`, `duplicate_request.rs`, `evidence_reconciliation.rs`, `external_receipt_lookup.rs`, `interrupted_assessment.rs`, `interrupted_consent_update.rs`, `interrupted_control_test.rs`, `interrupted_privacy_request.rs`, `interrupted_remediation.rs`, `operation_receipt.rs`, `privacy_request_operation_identity.rs`, `recovery_checkpoint.rs`, `recovery_evidence.rs`, `remediation_operation_identity.rs`, `submission_operation_identity.rs`, `uncertain_submission.rs`. Importing them does not activate policy or perform an external action. Verify the declared composition of these previously qualified child contracts: `assessment_operation_identity.rs`, `compliance_operation_identity.rs`, `conflicting_payload.rs`, `consent_operation_identity.rs`, `control_test_operation_identity.rs`, `duplicate_request.rs`, `evidence_reconciliation.rs`, `external_receipt_lookup.rs`, `interrupted_assessment.rs`, `interrupted_consent_update.rs`, `interrupted_control_test.rs`, `interrupted_privacy_request.rs`, `interrupted_remediation.rs`, `operation_receipt.rs`, `privacy_request_operation_identity.rs`, `recovery_checkpoint.rs`, `recovery_evidence.rs`, `remediation_operation_identity.rs`, `submission_operation_identity.rs`, `uncertain_submission.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
original scoped operation and qualified durable receipts
   ↓
Src Idempotency interface composition
   ↓
recoverable assessments and migration
~~~

# Scalability

No semantic limit is imposed on eligible idempotency module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `OutcomeUnknown`, `AuthorityRevoked`, `MigrationBlocked`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `OperationId`, `Scope`, `Fence`, `RecordRevision`, `SourceRef`, `EvidenceReceipt`, `SnapshotId`, `MappingEdition`, `Outcome`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. An authorized case update commits, reply lost; recover same result once. Changed source lineage with equal counts blocks migration and no closed case is silently rewritten. For this module, compare closure over `assessment_operation_identity.rs`, `compliance_operation_identity.rs`, `conflicting_payload.rs`, `consent_operation_identity.rs`, `control_test_operation_identity.rs`, `duplicate_request.rs`, `evidence_reconciliation.rs`, `external_receipt_lookup.rs`, `interrupted_assessment.rs`, `interrupted_consent_update.rs`, `interrupted_control_test.rs`, `interrupted_privacy_request.rs`, `interrupted_remediation.rs`, `operation_receipt.rs`, `privacy_request_operation_identity.rs`, `recovery_checkpoint.rs`, `recovery_evidence.rs`, `remediation_operation_identity.rs`, `submission_operation_identity.rs`, `uncertain_submission.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
